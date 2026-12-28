//! Preferences, plans and folders.
use crate::Result;
use serde::{Serialize, de::DeserializeOwned};
use spareseat_shared::{EXPORTS, Plan, Settings};
use std::{
    fs,
    path::{Path, PathBuf},
    time::{Duration, Instant},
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
    fs::create_dir_all(dir).map_err(|e| lost(dir, e))?;
    let mut tmp = tempfile::NamedTempFile::new_in(dir).map_err(|e| lost(dir, e))?;
    serde_json::to_writer_pretty(&mut tmp, value).map_err(|e| lost(file, e))?;
    place(tmp, file)
}
/// The error code of a file that could not be saved, with the file and the system's reason for the person.
pub(crate) fn lost(file: &Path, why: impl std::fmt::Display) -> String {
    format!("save|{}: {why}", file.display())
}
/// Puts a finished file in its place.
pub(crate) fn place(tmp: tempfile::NamedTempFile, to: &Path) -> Result<()> {
    let mut tmp = Some(tmp);
    patient(to, || {
        let Some(t) = tmp.take() else { return Ok(()) };
        t.persist(to).map(drop).map_err(|e| {
            tmp = Some(e.file);
            e.error
        })
    })
}
/// On Windows a virus scanner or the search may hold a file for a moment, so this tries for two seconds.
pub(crate) fn patient<T>(file: &Path, mut go: impl FnMut() -> std::io::Result<T>) -> Result<T> {
    let end = Instant::now() + Duration::from_secs(2);
    loop {
        match go() {
            Ok(v) => return Ok(v),
            // 32 and 33: another program uses the file, or a part of it.
            Err(e) if cfg!(windows) && Instant::now() < end && (e.kind() == std::io::ErrorKind::PermissionDenied || matches!(e.raw_os_error(), Some(32 | 33))) => {
                std::thread::sleep(Duration::from_millis(50));
            }
            Err(e) => return Err(lost(file, e)),
        }
    }
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;
    #[test]
    fn saves_while_another_program_reads_the_file() {
        use std::os::windows::fs::OpenOptionsExt;
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("settings.json");
        write(&file, &1).unwrap();
        // Others may read it, but not replace it. That is how a scanner opens a file.
        let held = fs::OpenOptions::new().read(true).share_mode(1).open(&file).unwrap();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(500));
            drop(held);
        });
        write(&file, &2).unwrap();
        assert_eq!(read::<i32>(&file), Some(2));
        let _held = fs::OpenOptions::new().read(true).share_mode(1).open(&file).unwrap();
        let e = write(&file, &3).unwrap_err();
        println!("{e}");
        assert!(e.starts_with("save|") && e.contains("settings.json"), "{e}");
    }
}
