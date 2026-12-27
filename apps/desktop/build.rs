use std::{
    env,
    fs::{self, File},
    io::Read,
    path::{Path, PathBuf},
};

const NAMES: [&str; 2] = ["RUSSY_CROSS", "RUSSY-CROSS"];
const MAX: u64 = 256 * 1024;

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

fn read_env_file(path: &Path) -> Option<String> {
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

fn embed_klipy_key() {
    println!("cargo:rerun-if-env-changed=RUSSY_CROSS");
    println!("cargo:rerun-if-env-changed=RUSSY-CROSS");
    println!("cargo:rerun-if-changed=../../.env");
    let dotenv = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.env");
    let key = NAMES
        .iter()
        .find_map(|name| env::var(name).ok().and_then(|v| validate(&v)))
        .or_else(|| read_env_file(&dotenv));
    let out = PathBuf::from(env::var_os("OUT_DIR").expect("OUT_DIR")).join("klipy_key.rs");
    let contents = match key {
        Some(value) => format!("pub(super) const EMBEDDED: Option<&str> = Some({value:?});\n"),
        None => "pub(super) const EMBEDDED: Option<&str> = None;\n".to_owned(),
    };
    fs::write(out, contents).expect("write klipy_key.rs");
}

fn main() {
    println!("cargo:rerun-if-changed=assets/russy.ico");
    embed_klipy_key();
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        winresource::WindowsResource::new()
            .set_icon("assets/russy.ico")
            .set("FileDescription", "Russy")
            .set("ProductName", "Russy")
            .set("OriginalFilename", "Russy.exe")
            .compile()
            .expect("embed Russy icon in the Windows executable");
    }
}
