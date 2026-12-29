//! Download VISE (github.com/letilav0/VISE, MIT) beside the core when the
//! player turns it on, and take back only the files this launcher put there.
//! None of VISE's files are in our package.
//!
//! The pinned runner archive holds VISE's `xinput1_4.dll` proxy, which loads
//! `vise_core.dll` from the same folder, ViceHook by Ethan Aldrich, the Luau
//! runtime (`plugins/vise-luau.asi`) and an optional Kerosene archive, all MIT.
//! The files go where VISE's own installer puts them for a runner: beside
//! `svice.exe`. The install record uses the format of VISE's installer, so its
//! own tools can update or remove this install as well.

use std::{
    borrow::Cow,
    collections::{BTreeMap, BTreeSet},
    fs::{self, File},
    io::{Read, Seek, SeekFrom, Write},
    path::{Path, PathBuf},
    time::Duration,
};

use anyhow::{Context, Result, ensure};
use serde::Serialize;
use sha2::{Digest, Sha256};

use super::{
    PROXY, PROXY_DISABLED, PROXY_OFF, create_dir, metadata, read_optional, rename_new, runner,
    safe_name,
};
use crate::config::Config;

pub const VERSION: &str = "1.2.1";
const BUNDLE: &str = "VISE-Runner-Bundle-1.2.1-windows-x64";
// VISE's own release. The SHA-256 is the one in that release's SHA256SUMS.txt,
// which VISE signs with minisign. The pin makes the host irrelevant to what runs.
const SHA256: &str = "b874dc72a866b4664751e998f58dc87a9cf3fdd95afe233f6984e1f7f20348aa";
const SIZE: u64 = 19_389_362;
const MAX_FILE: u64 = 64 * 1024 * 1024;
/// VISE's installer writes this record. Its tools read `file_hashes`.
const MANIFEST: &str = ".vise-install-manifest.json";
const SCHEMA: &str = "vise.installer_manifest.v1";
const OWNER: &str = "smirnoff-vICE";
const CORE: &str = "vise_core.dll";
const BRIDGE: &str = "ViceHook.dll";

// VISE's installer writes these on a new install (Install-VISE.ps1:
// DEFAULT_VISE_INI and DEFAULT_VICEHOOK_INI). The overlay line lets ViceHook
// draw, and Scroll Lock keeps Insert free for the VISE menu.
const VISE_INI: &str = "[vise]\ntick_hz = 60\ngame_tick = frame\nlog_level = info\nenable_luau_watch = true\n\
enable_overlay = true\n# Optional QoL: set any to true to enable.\nhide_cursor = false\nauto_skip_intro = false\n\
skip_intro_videos = false\n\n[luau]\nmax_scripts = 64\n";
const VICEHOOK_INI: &str = "[keys]\r\nreload_key=145\r\n";

fn url() -> String {
    format!("https://github.com/letilav0/VISE/releases/download/v{VERSION}/{BUNDLE}.zip")
}

/// What the Mods page offers while VISE is not installed.
#[derive(Debug, Serialize)]
pub struct Offer {
    pub version: &'static str,
    pub size: u64,
}

pub fn offer() -> Offer {
    Offer {
        version: VERSION,
        size: SIZE,
    }
}

/// Where a file of the archive goes, relative to the core's folder: the
/// runtime, its plugins, scripts and profiles, and the licences. Not the
/// installers, tools, SDK, documents or the optional Kerosene archive. VISE's
/// `mods/` notes are left out too: that name is our native mods folder.
fn destination(name: &str) -> Option<String> {
    let rel = name.strip_prefix(BUNDLE)?.strip_prefix('/')?;
    if rel.is_empty() || rel.ends_with('/') {
        return None;
    }
    if matches!(
        rel,
        "xinput1_4.dll" | "vise_core.dll" | "ViceHook.dll" | "vise-bundle.json"
    ) {
        return Some(rel.to_owned());
    }
    if let Some(licence) = rel.strip_prefix("licenses/") {
        return Some(format!("licenses/VISE/{licence}"));
    }
    ["profiles/", "plugins/", "scripts/"]
        .iter()
        .any(|folder| rel.starts_with(folder))
        .then(|| rel.to_owned())
}

/// A path from the archive or the record, checked part by part.
fn relative(rel: &str) -> Result<PathBuf> {
    let mut path = PathBuf::new();
    for part in rel.split('/') {
        ensure!(
            safe_name(part) && part != "." && part != "..",
            "Unexpected VISE path: {rel}"
        );
        path.push(part);
    }
    Ok(path)
}

fn digest(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

/// The files this launcher installed, by the record it wrote. None for an
/// install made by anything else.
fn owned(dir: &Path) -> Result<Option<BTreeMap<String, String>>> {
    let Some(bytes) = read_optional(&dir.join(MANIFEST), 4 * 1024 * 1024)? else {
        return Ok(None);
    };
    let manifest: serde_json::Value =
        serde_json::from_slice(&bytes).context("Reading the VISE install record")?;
    if manifest["schema"] != SCHEMA || manifest["installed_by"] != OWNER {
        return Ok(None);
    }
    let hashes = manifest["file_hashes"]
        .as_object()
        .context("The VISE install record has no file list")?;
    let mut files = BTreeMap::new();
    for (rel, hash) in hashes {
        let hash = hash
            .as_str()
            .filter(|h| h.len() == 64 && h.bytes().all(|b| b.is_ascii_hexdigit()))
            .context("Invalid hash in the VISE install record")?;
        relative(rel)?;
        files.insert(rel.clone(), hash.to_ascii_lowercase());
    }
    Ok(Some(files))
}

/// Whether this launcher installed the VISE in `dir`.
pub(crate) fn managed(dir: &Path) -> bool {
    owned(dir).ok().flatten().is_some()
}

fn write_manifest(dir: &Path, exe: &str, files: &BTreeMap<String, String>) -> Result<()> {
    let manifest = serde_json::json!({
        "schema": SCHEMA,
        "bundle_name": BUNDLE,
        "trainer_menu": "vise",
        "runner_exes": [exe],
        "backed_up_existing_xinput": false,
        "backed_up_existing_vicehook": false,
        "installed_files": files.keys().collect::<Vec<_>>(),
        "file_hashes": files,
        "installed_by": OWNER,
        "version": VERSION,
    });
    let mut bytes = serde_json::to_vec_pretty(&manifest)?;
    bytes.push(b'\n');
    crate::settings::atomic_write(&dir.join(MANIFEST), &bytes)
        .context("Saving the VISE install record")
}

fn download(dir: &Path) -> Result<File> {
    let client = reqwest::Client::builder()
        .https_only(true)
        .connect_timeout(Duration::from_secs(15))
        .read_timeout(Duration::from_secs(60))
        .timeout(Duration::from_secs(900))
        .user_agent(format!("smirnoff-vICE/{}", crate::updater::CURRENT_VERSION))
        .build()?;
    let problem = |error: reqwest::Error| crate::transfer::download_error("VISE", &error);
    let transfer = async {
        let mut response = client
            .get(url())
            .send()
            .await
            .and_then(reqwest::Response::error_for_status)
            .map_err(problem)?;
        ensure!(
            response.content_length().is_none_or(|bytes| bytes == SIZE),
            "The VISE archive does not have the expected size"
        );
        let mut archive = tempfile::tempfile_in(dir)?;
        let mut hash = Sha256::new();
        let mut bytes = 0u64;
        while let Some(chunk) = response.chunk().await.map_err(problem)? {
            bytes += chunk.len() as u64;
            ensure!(bytes <= SIZE, "The VISE archive is larger than expected");
            hash.update(&chunk);
            archive.write_all(&chunk)?;
        }
        let actual = format!("{:x}", hash.finalize());
        ensure!(
            actual.eq_ignore_ascii_case(SHA256),
            "SHA-256 mismatch for {BUNDLE}.zip. Expected {SHA256}, received {actual}"
        );
        archive.seek(SeekFrom::Start(0))?;
        Ok::<_, anyhow::Error>(archive)
    };
    tauri::async_runtime::block_on(transfer)
}

/// Downloads the pinned archive, checks it and installs VISE beside the core.
/// VISE is on once this returns.
pub fn install(config: &Config) -> Result<()> {
    let dir = runner(config)?;
    let exe = config
        .paths
        .larp_exe
        .file_name()
        .and_then(|name| name.to_str())
        .context("Missing core executable")?
        .to_owned();
    // What is left of an earlier install by this launcher goes first.
    if owned(dir)?.is_some() {
        remove_files(dir)?;
    }
    install_from(dir, &exe, || download(dir))
}

fn install_from(dir: &Path, exe: &str, archive: impl FnOnce() -> Result<File>) -> Result<()> {
    for name in [PROXY, PROXY_OFF, PROXY_DISABLED, CORE, BRIDGE, MANIFEST] {
        ensure!(
            metadata(&dir.join(name))?.is_none(),
            "{name} is already beside {exe}. Remove the other VISE or ViceHook first, or keep managing it yourself."
        );
    }
    let mut archive = zip::ZipArchive::new(archive()?).context("Opening the VISE archive")?;
    let names = archive
        .file_names()
        .map(|name| name.map(Cow::into_owned))
        .collect::<Result<Vec<_>, _>>()
        .context("Reading the VISE archive")?;
    // Unpack beside the core so each move into place is a rename.
    let staging = tempfile::tempdir_in(dir)?;
    let mut files = BTreeMap::new();
    for name in names {
        let Some(rel) = destination(&name) else {
            continue;
        };
        let path = relative(&rel)?;
        // A file the player already has there stays theirs.
        if metadata(&dir.join(&path))?.is_some() {
            continue;
        }
        let entry = archive.by_name(&name).context("Reading the VISE archive")?;
        ensure!(
            entry.is_file(),
            "Unexpected entry in the VISE archive: {rel}"
        );
        let mut bytes = Vec::new();
        entry.take(MAX_FILE + 1).read_to_end(&mut bytes)?;
        ensure!(
            bytes.len() as u64 <= MAX_FILE,
            "{rel} in the VISE archive is too large"
        );
        let out = staging.path().join(&path);
        fs::create_dir_all(out.parent().context("Missing folder")?)?;
        fs::write(&out, &bytes)?;
        files.insert(rel, digest(&bytes));
    }
    for (rel, text) in [("vise.ini", VISE_INI), ("ViceHook.ini", VICEHOOK_INI)] {
        if metadata(&dir.join(rel))?.is_none() {
            fs::write(staging.path().join(rel), text)?;
            files.insert(rel.to_owned(), digest(text.as_bytes()));
        }
    }
    for required in [PROXY, CORE, BRIDGE] {
        ensure!(
            files.contains_key(required),
            "The VISE archive is incomplete"
        );
    }
    // Record first, so an install that stops halfway can still be taken back.
    write_manifest(dir, exe, &files)?;
    // The proxy goes last: until it is there, nothing loads VISE.
    let mut order: Vec<&String> = files.keys().filter(|rel| *rel != PROXY).collect();
    order.extend(files.keys().filter(|rel| *rel == PROXY));
    let mut moved = Vec::new();
    let result = (|| -> Result<()> {
        for rel in order {
            let path = relative(rel)?;
            let target = dir.join(&path);
            create_dir(target.parent().context("Missing folder")?)?;
            rename_new(&staging.path().join(&path), &target)
                .with_context(|| format!("Installing {}", target.display()))?;
            moved.push(target);
        }
        Ok(())
    })();
    if let Err(error) = result {
        for path in moved.iter().rev() {
            let _ = fs::remove_file(path);
        }
        remove_empty_folders(dir, files.keys());
        let _ = fs::remove_file(dir.join(MANIFEST));
        return Err(error);
    }
    Ok(())
}

/// Takes back the files this launcher installed. A file whose bytes changed
/// since stays, as does anything else in those folders. Returns how many stayed.
pub fn remove(config: &Config) -> Result<usize> {
    remove_files(runner(config)?)
}

/// A file and the names VISE and the Mods page park it under when it is off.
fn places(path: &Path) -> Vec<PathBuf> {
    let suffixed = |suffix: &str| {
        let mut name = path.as_os_str().to_owned();
        name.push(suffix);
        PathBuf::from(name)
    };
    let mut places = vec![path.to_owned(), suffixed(".off"), suffixed(".disabled")];
    if let (Some(parent), Some(name)) = (path.parent(), path.file_name()) {
        places.push(parent.join(".disabled").join(name));
    }
    places
}

fn remove_files(dir: &Path) -> Result<usize> {
    let files = owned(dir)?
        .context("This launcher did not install this VISE. Remove it with VISE's own tools.")?;
    let mut kept = 0;
    for (rel, hash) in &files {
        for place in places(&dir.join(relative(rel)?)) {
            match metadata(&place) {
                Ok(None) => continue,
                Ok(Some(meta)) if meta.is_file() => {
                    let same = read_optional(&place, MAX_FILE)
                        .ok()
                        .flatten()
                        .is_some_and(|bytes| digest(&bytes) == *hash);
                    if same {
                        fs::remove_file(&place).with_context(|| {
                            format!(
                                "Removing {}. Close the game and try again.",
                                place.display()
                            )
                        })?;
                    } else {
                        kept += 1;
                    }
                }
                _ => kept += 1,
            }
        }
    }
    remove_empty_folders(dir, files.keys());
    fs::remove_file(dir.join(MANIFEST)).context("Removing the VISE install record")?;
    Ok(kept)
}

/// Removes the folders of `files` that are empty now, deepest first, and the
/// `.disabled` folders in them. A folder with anything left in it stays.
fn remove_empty_folders<'a>(dir: &Path, files: impl Iterator<Item = &'a String>) {
    let mut folders = BTreeSet::new();
    for rel in files {
        let Ok(path) = relative(rel) else {
            continue;
        };
        let mut parent = path.parent();
        while let Some(folder) = parent.filter(|p| !p.as_os_str().is_empty()) {
            folders.insert(dir.join(folder));
            parent = folder.parent();
        }
    }
    let mut folders: Vec<_> = folders.into_iter().collect();
    folders.sort_by_key(|p| std::cmp::Reverse(p.components().count()));
    for folder in folders {
        for path in [folder.join(".disabled"), folder] {
            if metadata(&path).ok().flatten().is_some_and(|m| m.is_dir()) {
                let _ = fs::remove_dir(&path);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn the_archive_is_vises_own_release() {
        let url = url();
        assert!(url.starts_with("https://github.com/letilav0/VISE/releases/download/"));
        assert!(url.ends_with(&format!("/v{VERSION}/{BUNDLE}.zip")));
        assert!(BUNDLE.contains(VERSION));
        assert_eq!(SHA256.len(), 64);
    }

    #[test]
    fn only_the_runtime_plugins_scripts_profiles_and_licences_are_installed() {
        let at = |rel: &str| destination(&format!("{BUNDLE}/{rel}"));
        for rel in [
            "xinput1_4.dll",
            "vise_core.dll",
            "ViceHook.dll",
            "vise-bundle.json",
            "plugins/vise-luau.asi",
            "plugins/.disabled/hello.asi",
            "plugins/locales/es.json",
            "scripts/lib/ui_kit.luau",
            "profiles/1.0.2.1.json",
        ] {
            assert_eq!(at(rel).as_deref(), Some(rel));
        }
        assert_eq!(
            at("licenses/VISE.txt").as_deref(),
            Some("licenses/VISE/VISE.txt")
        );
        for rel in [
            "Install-VISE.cmd",
            "Install-VISE.ps1",
            "Install-VISE.sh",
            "README.md",
            "SHA256SUMS.txt",
            "vise.ini",
            "optional/kerosene.zip",
            "tools/vise-manage.py",
            "sdk/luau/vise.d.luau",
            "docs/compat-layer.md",
            "mods/README.txt",
            "plugins/",
        ] {
            assert_eq!(at(rel), None, "{rel}");
        }
        assert_eq!(destination("other/xinput1_4.dll"), None);
        assert!(relative("plugins/../svice.exe").is_err());
        assert!(relative("plugins\\a.asi").is_err());
        assert!(relative("/abs").is_err());
    }

    fn proxy() -> Vec<u8> {
        let mut proxy = b"MZ...vise_core_bootstrap\0".to_vec();
        proxy.extend(
            "VISE_XINPUT_NO_BOOTSTRAP\0"
                .encode_utf16()
                .flat_map(u16::to_le_bytes),
        );
        proxy
    }

    fn archive(dir: &Path) -> File {
        let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
        let options = zip::write::SimpleFileOptions::default();
        let files: [(&str, Vec<u8>); 7] = [
            ("xinput1_4.dll", proxy()),
            ("vise_core.dll", b"core".to_vec()),
            ("ViceHook.dll", b"bridge".to_vec()),
            ("vise-bundle.json", br#"{"features":["packages"]}"#.to_vec()),
            ("plugins/vise-luau.asi", b"luau".to_vec()),
            ("scripts/lib/helpers.luau", b"lib".to_vec()),
            ("Install-VISE.cmd", b"never".to_vec()),
        ];
        for (rel, bytes) in files {
            zip.start_file(format!("{BUNDLE}/{rel}"), options).unwrap();
            zip.write_all(&bytes).unwrap();
        }
        let bytes = zip.finish().unwrap().into_inner();
        let mut file = tempfile::tempfile_in(dir).unwrap();
        file.write_all(&bytes).unwrap();
        file.seek(SeekFrom::Start(0)).unwrap();
        file
    }

    #[test]
    fn install_puts_vise_beside_the_core_and_remove_takes_back_only_its_own_files() -> Result<()> {
        let temp = tempfile::tempdir()?;
        let dir = temp.path().join("runner");
        fs::create_dir_all(dir.join("scripts"))?;
        fs::write(dir.join("scripts/mine.luau"), b"player")?;
        install_from(&dir, "svice.exe", || Ok(archive(&dir)))?;
        for rel in [
            PROXY,
            CORE,
            BRIDGE,
            "vise.ini",
            "ViceHook.ini",
            "plugins/vise-luau.asi",
            "scripts/lib/helpers.luau",
        ] {
            assert!(dir.join(rel).is_file(), "{rel}");
        }
        assert!(!dir.join("Install-VISE.cmd").exists());
        assert!(managed(&dir));
        // Our own reader of the folder accepts the proxy and the record.
        super::super::verify_proxy(&dir, &dir.join(PROXY))?;
        let settings = super::super::vise_config(&dir)?;
        assert!(settings.watch);
        assert!(super::super::loads_packages(&dir));
        // A second install never writes over the first.
        assert!(install_from(&dir, "svice.exe", || Ok(archive(&dir))).is_err());

        // Off parks the proxy, and remove finds it there.
        fs::rename(dir.join(PROXY), dir.join(PROXY_OFF))?;
        fs::create_dir(dir.join("plugins/.disabled"))?;
        fs::rename(
            dir.join("plugins/vise-luau.asi"),
            dir.join("plugins/.disabled/vise-luau.asi"),
        )?;
        fs::write(dir.join("vise.ini"), b"[vise]\nlog_level = debug\n")?;
        assert_eq!(remove_files(&dir)?, 1);
        assert!(dir.join("vise.ini").is_file());
        assert!(dir.join("scripts/mine.luau").is_file());
        for rel in [
            PROXY,
            PROXY_OFF,
            CORE,
            BRIDGE,
            "ViceHook.ini",
            "plugins",
            "scripts/lib",
            MANIFEST,
        ] {
            assert!(!dir.join(rel).exists(), "{rel}");
        }
        assert!(!managed(&dir));
        assert!(remove_files(&dir).is_err());
        Ok(())
    }

    #[test]
    fn another_proxy_or_install_record_is_never_replaced() -> Result<()> {
        let temp = tempfile::tempdir()?;
        let dir = temp.path().to_owned();
        for name in [PROXY, BRIDGE, MANIFEST] {
            fs::write(dir.join(name), b"theirs")?;
            assert!(install_from(&dir, "svice.exe", || Ok(archive(&dir))).is_err());
            assert_eq!(fs::read(dir.join(name))?, b"theirs");
            assert!(!dir.join(CORE).exists());
            fs::remove_file(dir.join(name))?;
        }
        // VISE's own installer wrote this one: it is not ours to remove.
        fs::write(
            dir.join(MANIFEST),
            br#"{"schema":"vise.installer_manifest.v1","file_hashes":{}}"#,
        )?;
        assert!(!managed(&dir));
        assert!(remove_files(&dir).is_err());
        assert!(dir.join(MANIFEST).exists());
        Ok(())
    }

    #[test]
    fn a_failed_archive_leaves_nothing_behind() -> Result<()> {
        let temp = tempfile::tempdir()?;
        let dir = temp.path().to_owned();
        assert!(install_from(&dir, "svice.exe", || anyhow::bail!("SHA-256 mismatch")).is_err());
        assert_eq!(fs::read_dir(&dir)?.count(), 0);
        Ok(())
    }
}
