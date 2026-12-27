//! Preferences, plans and folders.
use crate::Result;
use serde::{Serialize, de::DeserializeOwned};
use spareseat_shared::{EXPORTS, Plan, Settings};
use std::{
    fs,
    path::{Path, PathBuf},
};

/// SPARESEAT_HOME keeps everything in one folder, for tests and portable use.
fn home() -> Option<PathBuf> {
    std::env::var_os("SPARESEAT_HOME").map(PathBuf::from)
}
pub fn config_dir() -> PathBuf {
    home().unwrap_or_else(|| dirs::config_dir().unwrap_or_default().join("SpareSeat"))
}
pub fn data_dir() -> PathBuf {
    // On Windows the plain name is where the installer puts the program.
    let name = if cfg!(windows) { "SpareSeat Data" } else { "SpareSeat" };
    home().unwrap_or_else(|| dirs::data_local_dir().unwrap_or_default().join(name))
}
pub fn load() -> Settings {
    tidy(read(&config_dir().join("settings.json")).unwrap_or_default())
}
/// Puts values that a file or the interface got wrong back into their limits.
pub fn tidy(mut s: Settings) -> Settings {
    if !Path::new(&s.folder).is_absolute() {
        let base = dirs::document_dir().or_else(dirs::home_dir).unwrap_or_default();
        s.folder = base.join("SpareSeat").to_string_lossy().into_owned();
    }
    s.name = s.name.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(40).collect();
    s.lobby_minutes = s.lobby_minutes.clamp(1, 120);
    s.alone_minutes = s.alone_minutes.min(120);
    s.quiet_minutes = s.quiet_minutes.min(240);
    s.max_hours = s.max_hours.clamp(1, 24);
    s.fps = s.fps.clamp(5, 60);
    s.height = s.height.clamp(480, 2160);
    s.threads = s.threads.min(64);
    s.exports.retain(|e| EXPORTS.contains(&e.as_str()));
    if s.file_name.trim().is_empty() {
        s.file_name = Settings::default().file_name;
    }
    s
}
pub fn save(s: &Settings) -> Result<()> {
    write(&config_dir().join("settings.json"), s)
}
pub fn plans() -> Vec<Plan> {
    read(&config_dir().join("plans.json")).unwrap_or_default()
}
pub fn save_plans(p: &[Plan]) -> Result<()> {
    write(&config_dir().join("plans.json"), &p)
}

pub(crate) fn read<T: DeserializeOwned>(file: &Path) -> Option<T> {
    serde_json::from_slice(&fs::read(file).ok()?).ok()
}
/// Writes next to the old file first, so a crash never leaves half a file.
pub(crate) fn write(file: &Path, value: &impl Serialize) -> Result<()> {
    let dir = file.parent().ok_or("save")?;
    fs::create_dir_all(dir).map_err(|_| "save")?;
    let mut tmp = tempfile::NamedTempFile::new_in(dir).map_err(|_| "save")?;
    serde_json::to_writer_pretty(&mut tmp, value).map_err(|_| "save")?;
    tmp.persist(file).map_err(|_| "save")?;
    Ok(())
}
