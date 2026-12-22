//! Backups live beside the active tree on the same filesystem:
//! <data>/7952987A/saves-backup-v1-<Unix nanoseconds>/{backup.json,saves/}.
//! Old saves-backup-<Unix nanoseconds> directories contain the tree directly.
//! Only successfully published v1 backups participate in automatic retention.

use super::*;
use std::time::Duration;

const PREFIX: &str = "saves-backup-v1-";
const LEGACY: &str = "saves-backup-";
const RECORD: &str = "backup.json";
const KEEP: usize = 10;
const DAY: Duration = Duration::from_secs(24 * 60 * 60);

#[derive(Debug, Serialize, Deserialize)]
struct Record {
    id: String,
    reason: String,
    slots: usize,
    // Older v1 records only carry a slot count.
    #[serde(skip_serializing_if = "Option::is_none")]
    story_bytes: Option<u64>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Backup {
    pub(super) id: String,
    pub(super) path: PathBuf,
    pub(super) created: u64,
    pub(super) slots: usize,
    pub(super) reason: String,
    #[serde(skip)]
    story_bytes: Option<u64>,
}

fn timestamp(id: &str) -> Option<u64> {
    let stamp = id
        .strip_prefix(PREFIX)
        .or_else(|| id.strip_prefix(LEGACY))?;
    let nanos = stamp.parse::<u64>().ok()?;
    (nanos.to_string() == stamp).then_some(nanos)
}

pub(super) fn lookup(title: &Path, id: &str) -> Result<Backup> {
    // Validate before joining. In particular, never accept a path from the UI.
    let nanos = timestamp(id).context("Invalid save backup ID")?;
    let root = title.join(id);
    ensure!(
        regular_directory(&root)?,
        "Backup no longer exists at {}",
        root.display()
    );
    let (path, slots, reason, story_bytes) = if id.starts_with(PREFIX) {
        let path = root.join("saves");
        let file = root.join(RECORD);
        ensure!(
            regular_directory(&path)? && data_file(&file),
            "Incomplete backup at {}",
            root.display()
        );
        let record: Record = serde_json::from_slice(
            &fs::read(&file).with_context(|| format!("Reading {}", file.display()))?,
        )
        .with_context(|| format!("Invalid backup record at {}", file.display()))?;
        ensure!(record.id == id, "Backup ID mismatch at {}", root.display());
        (path, record.slots, record.reason, record.story_bytes)
    } else {
        let slots = story_slots(&root).0;
        (root, slots, "Before import".into(), None)
    };
    Ok(Backup {
        id: id.into(),
        path,
        created: nanos / 1_000_000_000,
        slots,
        reason,
        story_bytes,
    })
}

pub(super) fn list(title: &Path) -> Result<Vec<Backup>> {
    if !title.try_exists()? {
        return Ok(Vec::new());
    }
    let mut backups = Vec::new();
    for entry in fs::read_dir(title).with_context(|| format!("Reading {}", title.display()))? {
        let entry = entry?;
        let id = entry.file_name();
        // Leave foreign, incomplete or damaged backups alone. One unreadable
        // record must not prevent recovery from another backup.
        if let Some(id) = id.to_str()
            && timestamp(id).is_some()
            && let Ok(backup) = lookup(title, id)
        {
            backups.push(backup);
        }
    }
    backups.sort_by_cached_key(|b| std::cmp::Reverse(timestamp(&b.id)));
    Ok(backups)
}

fn check_contents(backup: &Backup, saves: &Path) -> Result<u64> {
    validate_staged_saves(saves)?;
    let found = inventory(saves);
    let slots = found.slots.len();
    ensure!(
        slots == backup.slots && (slots > 0 || backup.id.starts_with(PREFIX)),
        "Backup at {} is incomplete. Expected {} slots, found {}.",
        backup.path.display(),
        backup.slots,
        slots
    );
    Ok(found.story_bytes)
}

// Restore copies the whole tree first. Check that the same entries can be
// opened without following links, including files outside the story slots.
// Don't copy the blobs or create staging directories during cleanup.
fn check_for_retention(backup: &Backup) -> Result<()> {
    let mut pending = vec![backup.path.clone()];
    while let Some(dir) = pending.pop() {
        for entry in fs::read_dir(dir)? {
            let entry = entry?;
            let metadata = entry.metadata()?;
            ensure!(!linked(&metadata), "Linked save entry");
            if metadata.is_dir() {
                pending.push(entry.path());
            } else {
                ensure!(metadata.is_file(), "Unexpected save entry");
                fs::File::open(entry.path())?;
            }
        }
    }
    // Keep recovery available even if sizes changed. Only retention needs
    // evidence that this copy can safely replace another one.
    let bytes = check_contents(backup, &backup.path)?;
    ensure!(
        backup.story_bytes.is_none_or(|expected| bytes == expected),
        "Story data size changed"
    );
    Ok(())
}

fn prune(title: &Path, now: Duration, protected: &str) -> Result<()> {
    let mut managed = list(title)?;
    let stamp = |b: &Backup| Duration::from_nanos(timestamp(&b.id).unwrap());
    // After a clock correction, future copies cannot prove which story is newer.
    managed.retain(|b| b.id.starts_with(PREFIX) && stamp(b) <= now);
    let expired = |b: &Backup| b.id != protected && now.saturating_sub(stamp(b)) >= DAY;
    // Avoid walking save trees unless at least one removal is possible.
    if !managed.iter().skip(KEEP).any(expired) {
        return Ok(());
    }

    // A readable record alone doesn't prove we can restore the backup.
    // Leave suspect trees alone, and never trade the last story for empty saves.
    let mut kept = 0;
    let mut kept_story = false;
    for (index, backup) in managed.iter().enumerate() {
        if kept + (managed.len() - index) <= KEEP {
            break; // Even if all remaining copies pass, none can expire.
        }
        if kept >= KEEP && !expired(backup) && (kept_story || backup.slots == 0) {
            continue; // This recent copy cannot affect either protection.
        }
        if check_for_retention(backup).is_err() {
            continue;
        }
        let first_story = !kept_story && backup.slots > 0;
        kept_story |= first_story;
        if kept < KEEP || first_story || !expired(backup) {
            kept += 1;
            continue;
        }
        // A read error or a foreign file must never count as a managed entry.
        let root = title.join(&backup.id);
        let mut names = fs::read_dir(&root)?
            .take(3)
            .map(|entry| entry.map(|e| e.file_name()))
            .collect::<io::Result<Vec<_>>>()?;
        names.sort_unstable();
        if names == [RECORD, "saves"] {
            fs::remove_dir_all(&root)?;
        }
    }
    Ok(())
}

fn prepare(title: &Path, reason: Reason, found: Inventory, copy: Option<&Path>) -> Result<Backup> {
    let stamp = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH)?;
    let id = format!("{PREFIX}{}", stamp.as_nanos());
    let root = title.join(&id);
    ensure!(!root.try_exists()?, reason.collision());
    let reason = reason.description();
    let slots = found.slots.len();
    let story_bytes = Some(found.story_bytes);
    let record = Record {
        id: id.clone(),
        reason: reason.clone(),
        slots,
        story_bytes,
    };
    let staging = tempfile::tempdir_in(title)?;
    if let Some(current) = copy {
        copy_tree(current, &staging.path().join("saves"))
            .with_context(|| format!("Backing up {}", current.display()))?;
    }
    fs::write(staging.path().join(RECORD), serde_json::to_vec(&record)?)
        .with_context(|| format!("Writing backup record for {}", root.display()))?;
    fs::rename(staging.path(), &root)
        .with_context(|| format!("Creating backup at {}", root.display()))?;
    Ok(Backup {
        id,
        path: root.join("saves"),
        created: stamp.as_secs(),
        slots,
        reason,
        story_bytes,
    })
}

fn finish(title: &Path, backup: &Backup) {
    if let Ok(now) = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH)
        && let Err(error) = prune(title, now, &backup.id)
    {
        // A completed import must not look like a failed one and prompt a retry.
        eprintln!("Could not remove old save backups: {error:#}");
    }
}

pub(super) fn snapshot(title: &Path, reason: Reason) -> Result<Backup> {
    let current = title.join("saves");
    ensure!(
        regular_directory(&current)?,
        "No saves to back up at {}",
        current.display()
    );
    let backup = prepare(title, reason, inventory(&current), Some(&current))?;
    finish(title, &backup);
    Ok(backup)
}

pub(crate) fn before_update(base: &Path, version: &str) -> Result<()> {
    use crate::config::Config;
    let config = Config::read_saved(base)?.unwrap_or_else(|| Config::initial(base));
    let dir = config.paths.data_dir;
    if dir.as_os_str().is_empty() {
        return Ok(());
    }
    let title = crate::config::absolute(&dir)?.join(TITLE);
    if regular_directory(&title.join("saves"))? {
        crate::config::data_dir(&dir)?;
        snapshot(&title, Reason::Update(version.into()))?;
    }
    Ok(())
}

// Only remove the record if we know no displaced saves remain. Never entrust
// a live backup to a TempDir destructor: rollback itself can fail.
fn discard_empty(title: &Path, backup: &Backup) {
    let root = title.join(&backup.id);
    if matches!(fs::symlink_metadata(&backup.path), Err(e) if e.kind() == io::ErrorKind::NotFound) {
        let _ = fs::remove_file(root.join(RECORD));
        let _ = fs::remove_dir(root);
    }
}

pub(super) fn install(staged: &Path, title: &Path, reason: Reason) -> Result<Option<Backup>> {
    let action = if matches!(reason, Reason::Restore) {
        "Installing the restored saves"
    } else {
        "Installing the imported saves"
    };
    let active = title.join("saves");
    let backup = if regular_directory(&active)? {
        let backup = prepare(title, reason, inventory(&active), None)?;
        if let Err(error) = fs::rename(&active, &backup.path) {
            discard_empty(title, &backup);
            return Err(error).with_context(|| format!("Backing up {}", active.display()));
        }
        Some(backup)
    } else {
        None
    };
    let result = install_or_restore(
        staged,
        &active,
        backup.as_ref().map(|b| b.path.as_path()),
        action,
    );
    if let Some(b) = &backup {
        if result.is_ok() {
            finish(title, b);
        } else {
            discard_empty(title, b);
        }
    }
    result?;
    Ok(backup)
}

pub(super) fn restore(title: &Path, id: &str) -> Result<Option<String>> {
    let backup = lookup(title, id)?;
    let staging = tempfile::tempdir_in(title)?;
    let staged = staging.path().join("saves");
    copy_tree(&backup.path, &staged)
        .with_context(|| format!("Copying backup from {}", backup.path.display()))?;
    check_contents(&backup, &staged)?;
    Ok(install(&staged, title, Reason::Restore)
        .with_context(|| format!("Restoring backup from {}", backup.path.display()))?
        .map(|b| b.id))
}

#[cfg(test)]
fn recorded(title: &Path, stamp: Duration, slots: usize) -> PathBuf {
    let id = format!("{PREFIX}{}", stamp.as_nanos());
    let root = title.join(&id);
    fs::create_dir_all(root.join("saves")).unwrap();
    let record = Record {
        id,
        slots,
        reason: "Manual backup".into(),
        story_bytes: None,
    };
    fs::write(root.join(RECORD), serde_json::to_vec(&record).unwrap()).unwrap();
    root
}

#[cfg(test)]
fn add_story(root: &Path) -> PathBuf {
    let game = root.join("saves/profile/game");
    fs::create_dir_all(game.join("SARC0001")).unwrap();
    fs::write(game.join("SARC0001/save"), b"progress").unwrap();
    game
}

#[test]
fn failed_restores_cannot_evict_the_last_working_backup() {
    let temp = tempfile::tempdir().unwrap();
    let title = temp.path();
    let good = recorded(title, DAY, 1);
    add_story(&good);
    let id = good.file_name().unwrap().to_str().unwrap();

    // A snapshot can have a readable slot but an unusable Player container.
    let game = add_story(title);
    fs::write(game.join("Player"), b"not a directory").unwrap();
    for _ in 0..KEEP {
        let copy = snapshot(title, Reason::Manual).unwrap();
        assert_eq!(copy.slots, 1);
        assert!(restore(title, &copy.id).is_err());
    }
    assert!(good.exists(), "cleanup deleted the only usable backup");
    fs::write(game.join("SARC0001/save"), b"later").unwrap();
    restore(title, id).unwrap();
    assert_eq!(fs::read(game.join("SARC0001/save")).unwrap(), b"progress");
}

#[test]
fn missing_slots_neither_count_toward_retention_nor_get_pruned() {
    let temp = tempfile::tempdir().unwrap();
    let title = temp.path();
    let good = recorded(title, DAY, 1);
    add_story(&good);
    let incomplete = recorded(title, DAY * 2, 1);
    for i in 0..KEEP - 1 {
        add_story(&recorded(title, DAY * (3 + i as u32), 1));
    }
    prune(title, DAY * 30, "").unwrap();
    assert!(good.exists());
    add_story(&recorded(title, DAY * 20, 1));
    prune(title, DAY * 30, "").unwrap();
    assert!(!good.exists());
    assert!(incomplete.exists());
}

#[test]
fn an_unreadable_entry_outside_the_story_cannot_count_as_a_replacement() {
    let temp = tempfile::tempdir().unwrap();
    let title = temp.path();
    let good = recorded(title, DAY, 1);
    add_story(&good);
    for i in 0..KEEP {
        add_story(&recorded(title, DAY * (2 + i as u32), 1));
    }
    let newest = list(title).unwrap().remove(0);
    let extra = newest.path.join("other");
    #[cfg(windows)]
    let _locked = {
        use std::os::windows::fs::OpenOptionsExt;
        fs::File::options()
            .write(true)
            .create_new(true)
            .share_mode(0)
            .open(&extra)
            .unwrap()
    };
    #[cfg(unix)]
    std::os::unix::fs::symlink(&good, &extra).unwrap();
    assert!(restore(title, &newest.id).is_err());
    prune(title, DAY * 30, "").unwrap();
    assert!(good.exists());
}

#[test]
fn empty_snapshots_cannot_displace_the_last_story_backup() {
    let temp = tempfile::tempdir().unwrap();
    let title = temp.path();
    let good = recorded(title, DAY, 1);
    add_story(&good);
    for i in 0..KEEP {
        recorded(title, DAY * (2 + i as u32), 0);
    }
    prune(title, DAY * 30, "").unwrap();
    assert!(good.exists());
    add_story(&recorded(title, DAY * 20, 1));
    prune(title, DAY * 30, "").unwrap();
    assert!(!good.exists());
    assert_eq!(list(title).unwrap().len(), KEEP);
}

#[test]
fn a_future_backup_cannot_displace_a_current_one_or_the_last_story() {
    let temp = tempfile::tempdir().unwrap();
    let title = temp.path();
    let now = DAY * 30;
    let good = recorded(title, DAY, 1);
    add_story(&good);
    let future = recorded(title, now + Duration::from_nanos(1), 1);
    add_story(&future);
    for i in 0..KEEP - 1 {
        recorded(title, DAY * (2 + i as u32), 0);
    }
    prune(title, now, "").unwrap();
    assert!(good.exists() && future.exists());
    recorded(title, DAY * 20, 0);
    prune(title, now, "").unwrap();
    assert!(good.exists() && future.exists());
    // Once the clock catches up, the newer story can count as a replacement.
    prune(title, now + DAY, "").unwrap();
    assert!(!good.exists() && future.exists());
}

#[test]
fn a_shortened_story_cannot_count_as_a_replacement_even_if_the_slot_still_opens() {
    let temp = tempfile::tempdir().unwrap();
    let title = temp.path();
    let game = add_story(title);
    // The writer allows zero-byte blobs. Only a change in size is suspect.
    fs::write(game.join("SARC0001/empty"), b"").unwrap();
    let copy = snapshot(title, Reason::Manual).unwrap();
    let now = Duration::from_nanos(timestamp(&copy.id).unwrap()) + DAY * 2;
    let good = recorded(title, DAY, 1);
    add_story(&good);
    for i in 0..KEEP {
        recorded(title, DAY * (2 + i as u32), 0);
    }
    let payload = copy.path.join("profile/game/SARC0001/save");
    fs::write(&payload, b"p").unwrap();
    assert_eq!(story_slots(&copy.path).0, 1);
    prune(title, now, "").unwrap();
    assert!(good.exists() && copy.path.exists());
    fs::write(payload, b"progress").unwrap();
    prune(title, now, "").unwrap();
    assert!(!good.exists() && copy.path.exists());
}

#[test]
fn retention_checks_secondary_blob_sizes_without_restricting_manual_recovery() {
    let temp = tempfile::tempdir().unwrap();
    let title = temp.path();
    let game = title.join("saves/profile/game");
    let version = save_layout::container_dir(&game, "SARC0001").join("v1");
    fs::create_dir_all(&version).unwrap();
    let manifest = save_layout::manifest("SARC0001", "", &["first", "second"]);
    fs::write(version.join("manifest"), manifest).unwrap();
    fs::write(version.join("0"), b"progress").unwrap();
    fs::write(version.join("1"), b"more").unwrap();
    let copy = snapshot(title, Reason::Manual).unwrap();
    let backup = lookup(title, &copy.id).unwrap();
    check_for_retention(&backup).unwrap();
    let relative = version.strip_prefix(title.join("saves")).unwrap();
    fs::write(backup.path.join(relative).join("1"), b"").unwrap();
    assert_eq!(story_slots(&backup.path).0, 1);
    assert!(check_for_retention(&backup).is_err());
    restore(title, &copy.id).unwrap();
}

#[test]
fn retention_only_removes_managed_backups_outside_both_protections() {
    let temp = tempfile::tempdir().unwrap();
    let title = temp.path();
    let make = |stamp| recorded(title, stamp, 0);
    let now = DAY * 30;
    let old = make(DAY);
    let legacy = title.join("saves-backup-1234");
    fs::create_dir(&legacy).unwrap();
    let foreign = make(DAY * 2);
    fs::write(foreign.join("notes"), b"personal").unwrap();
    let damaged = make(DAY * 3);
    fs::write(damaged.join(RECORD), b"torn").unwrap();
    let recent = make(now - DAY + Duration::from_secs(1));
    for i in 0..KEEP {
        make(now - Duration::from_secs(i as u64));
    }
    prune(title, now, old.file_name().unwrap().to_str().unwrap()).unwrap();
    assert!(old.exists());
    prune(title, now, "").unwrap();
    assert!(!old.exists());
    assert!(legacy.exists() && foreign.exists() && damaged.exists() && recent.exists());
    assert_eq!(list(title).unwrap().len(), KEEP + 3);
    prune(title, now + DAY * 2, "").unwrap();
    assert!(!recent.exists());
    assert_eq!(list(title).unwrap().len(), KEEP + 2);
}
