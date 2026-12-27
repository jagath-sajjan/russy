//! Global preferences only. Never serialize the application or drafts.
use super::design::Appearance;
use directories::ProjectDirs;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Clone, Copy, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Preferences {
    pub appearance: Appearance,
    pub compact: bool,
    pub newline: bool,
    pub no_typing: bool,
    pub hide_counts: bool,
    pub no_images: bool,
    pub reduce_motion: bool,
    pub zoom: i8,
    pub tone: u8,
}
impl Preferences {
    pub fn scale(self) -> f32 {
        1. + 0.1 * f32::from(self.zoom.clamp(-1, 3))
    }
}
fn path() -> Option<PathBuf> {
    Some(
        ProjectDirs::from("org", "Russy", "Russy")?
            .config_dir()
            .join("appearance.json"),
    )
}
pub async fn load() -> Preferences {
    let Some(path) = path() else {
        return Preferences::default();
    };
    let Ok(data) = tokio::fs::read(path).await else {
        return Preferences::default();
    };
    serde_json::from_slice(&data).unwrap_or_default()
}
pub async fn save(prefs: Preferences) -> bool {
    let Some(path) = path() else { return false };
    let Some(parent) = path.parent() else {
        return false;
    };
    let Ok(bytes) = serde_json::to_vec(&prefs) else {
        return false;
    };
    tokio::fs::create_dir_all(parent).await.is_ok() && tokio::fs::write(path, bytes).await.is_ok()
}
#[test]
fn bounded_zoom_and_compatible_defaults() {
    let prefs: Preferences = serde_json::from_str(r#"{"zoom":100,"unknown":"field"}"#).unwrap();
    assert_eq!(prefs.scale(), 1.3);
    assert!(!prefs.no_images);
}
