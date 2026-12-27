//! Runtime-only configuration. Read one assignment, never execute a shell
//! or import unrelated values from an environment file.
use super::{MISSING, Outcome, PathBuf};
use directories::ProjectDirs;
use std::{env, fs::File, io::Read, path::Path};
const NAMES: [&str; 2] = ["RUSSY_CROSS", "RUSSY-CROSS"];
const MAX: u64 = 256 * 1024;
include!(concat!(std::env!("OUT_DIR"), "/klipy_key.rs"));
fn validate(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    let value = if trimmed.starts_with(['"', '\'']) {
        trimmed[1..].split_once(trimmed.chars().next()?)?.0
    } else {
        trimmed.split_whitespace().next()?
    };
    ((8..=512).contains(&value.len())
        && value
            .bytes()
            .all(|b| b.is_ascii_graphic() && !matches!(b, b'/' | b'#' | b'?')))
    .then(|| value.to_owned())
}
fn read(path: &Path) -> Option<String> {
    let file = File::open(path).ok()?;
    let metadata = file.metadata().ok()?;
    if !metadata.is_file() || metadata.len() > MAX {
        return None;
    }
    let mut text = String::new();
    file.take(MAX + 1).read_to_string(&mut text).ok()?;
    if text.len() as u64 > MAX {
        return None;
    }
    NAMES.iter().find_map(|&name| {
        text.lines().find_map(|line| {
            let line = line.trim_start_matches('\u{feff}').trim();
            let (k, v) = line
                .strip_prefix("export ")
                .unwrap_or(line)
                .split_once('=')?;
            if k.trim() == name { validate(v) } else { None }
        })
    })
}

pub(super) fn key(selected: Option<PathBuf>) -> Outcome<String> {
    if let Some(path) = selected {
        return read(&path).ok_or(MISSING);
    }
    if let Some(key) = NAMES
        .iter()
        .find_map(|name| env::var(name).ok().and_then(|v| validate(&v)))
    {
        return Ok(key);
    }
    let mut paths = Vec::new();
    if let Ok(root) = env::current_dir()
        && root.join("apps/desktop/Cargo.toml").is_file()
    {
        paths.push(root.join(".env"));
    }
    if let Ok(root) = env::current_dir()
        && root.ends_with("apps/desktop")
        && let Some(project) = root.ancestors().nth(2)
        && project.join("Cargo.toml").is_file()
    {
        paths.push(project.join(".env"));
    }
    if let Some(dirs) = ProjectDirs::from("org", "Russy", "Russy") {
        paths.push(dirs.config_dir().join(".env"));
    }
    if let Ok(exe) = env::current_exe()
        && let Some(parent) = exe.parent()
    {
        paths.push(parent.join(".env"));
        #[cfg(target_os = "macos")]
        if parent.ends_with("Contents/MacOS")
            && let Some(root) = parent.ancestors().nth(3)
        {
            paths.push(root.join(".env"));
        }
    }
    paths
        .iter()
        .find_map(|path| read(path))
        .or_else(|| EMBEDDED.map(str::to_owned))
        .ok_or(MISSING)
}
#[test]
fn parses_only_the_named_assignment_and_rejects_missing_values() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join(".env");
    std::fs::write(
        &path,
        "OTHER=test-only\n export RUSSY-CROSS = 'legacy-only' # note\nRUSSY_CROSS=primary-only\n",
    )
    .unwrap();
    assert_eq!(read(&path).as_deref(), Some("primary-only"));
    std::fs::write(
        &path,
        "OTHER=test-only\n export RUSSY-CROSS = 'fixture-only' # note\n",
    )
    .unwrap();
    assert_eq!(read(&path).as_deref(), Some("fixture-only"));
    std::fs::write(&path, "RUSSY_CROSS=\nRUSSY-CROSS=\nOTHER=unrelated\n").unwrap();
    assert!(read(&path).is_none());
}
