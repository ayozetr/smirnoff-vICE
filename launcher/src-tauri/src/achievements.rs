//! The Achievements page's command: how far the player is, from the file the
//! game keeps on this PC (`<data>/7952987A/achievements.json`, larp-hle
//! `modules/achievements.rs`). Read only; nothing is sent anywhere.
//! Adapted from Tequila v0.8.2 (`launcher/src-tauri/src/trophies.rs`), GPL-3.0-or-later.

use std::{fs, io, path::Path};

use anyhow::{Context, Result, ensure};
use serde::Serialize;

use crate::{Reply, config::Config, reply};

const TITLE: &str = "7952987A";
/// The game writes a few kilobytes; anything far larger is not its file.
const MAX_BYTES: u64 = 1 << 20;

#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Achievement {
    id: u32,
    percent: u8,
    /// Seconds since 1970; none if it was in the save before it was recorded.
    unlocked_at: Option<u64>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Achievements {
    /// The game has written its achievements down at least once.
    recorded: bool,
    achievements: Vec<Achievement>,
}

fn data(config: &Config) -> Result<&Path> {
    let dir = config.paths.data_dir.as_path();
    ensure!(!dir.as_os_str().is_empty(), "Choose the data directory in Settings → Launcher → Folders first.");
    Ok(dir)
}

fn parse(text: &str) -> Option<Vec<Achievement>> {
    let root: serde_json::Value = serde_json::from_str(text.trim_start_matches('\u{feff}')).ok()?;
    let mut all: Vec<Achievement> = root
        .get("entries")?
        .as_object()?
        .iter()
        .filter_map(|(id, entry)| {
            Some(Achievement {
                id: id.parse().ok()?,
                percent: entry.get("percent")?.as_u64()?.min(100) as u8,
                unlocked_at: entry.get("unlocked_at").and_then(|at| at.as_u64()).filter(|&at| at > 0),
            })
        })
        .collect();
    all.sort_by_key(|achievement| achievement.id);
    Some(all)
}

fn list(dir: &Path) -> Result<Achievements> {
    let file = dir.join(TITLE).join("achievements.json");
    let found = match fs::metadata(&file) {
        Ok(meta) => {
            ensure!(meta.is_file() && meta.len() <= MAX_BYTES, "{} cannot be read", file.display());
            let text = fs::read_to_string(&file).with_context(|| file.display().to_string())?;
            Some(parse(&text).with_context(|| format!("{} cannot be read", file.display()))?)
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => None,
        Err(error) => return Err(error).with_context(|| file.display().to_string()),
    };
    Ok(Achievements { recorded: found.is_some(), achievements: found.unwrap_or_default() })
}

#[tauri::command]
pub fn list_achievements(config: Config) -> Reply<Achievements> {
    reply(data(&config).and_then(list))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_games_file_is_read() {
        let dir = tempfile::tempdir().unwrap();
        let none = list(dir.path()).unwrap();
        assert!(!none.recorded && none.achievements.is_empty());
        fs::create_dir(dir.path().join(TITLE)).unwrap();
        let file = dir.path().join(TITLE).join("achievements.json");
        let text = r#"{ "schema": 1, "title_id": "7952987A", "seeded_quiet_import": true, "entries": {
            "19": { "percent": 100, "unlocked_at": 1798310619, "imported": false },
            "2": { "percent": 100, "unlocked_at": null, "imported": true },
            "34": { "percent": 21, "unlocked_at": null, "imported": false },
            "7": { "percent": 250, "unlocked_at": 0, "imported": false },
            "x": { "percent": 100 } } }"#;
        fs::write(&file, text).unwrap();
        let some = list(dir.path()).unwrap();
        assert!(some.recorded);
        let of = |id, percent, unlocked_at| Achievement { id, percent, unlocked_at };
        assert_eq!(some.achievements, [of(2, 100, None), of(7, 100, None), of(19, 100, Some(1_798_310_619)), of(34, 21, None)]);
        fs::write(&file, "{ half").unwrap();
        assert!(list(dir.path()).is_err(), "a broken file is not no achievements");
        fs::write(&file, vec![b' '; MAX_BYTES as usize + 1]).unwrap();
        assert!(list(dir.path()).is_err());
        assert!(data(&Config::default()).is_err());
    }
}
