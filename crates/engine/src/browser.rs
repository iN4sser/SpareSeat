//! Finds the person's Chrome, Edge, Brave or Chromium and opens SpareSeat's own window in it.
use crate::{Result, cdp::Cdp, settings};
use serde_json::json;
pub use spareseat_shared::Browser;
use std::{
    path::{Path, PathBuf},
    process::Stdio,
    time::Duration,
};
use tokio::process::{Child, Command};

/// The browsers on this computer, the best choice first.
pub fn find() -> Vec<Browser> {
    let mut list = Vec::new();
    let mut add = |name: &str, path: PathBuf| {
        if path.is_file() && !list.iter().any(|b: &Browser| b.name == name) {
            list.push(Browser { name: name.into(), path: path.to_string_lossy().into_owned() });
        }
    };
    if cfg!(target_os = "macos") {
        for name in ["Google Chrome", "Microsoft Edge", "Brave Browser", "Chromium"] {
            for base in [PathBuf::from("/Applications"), dirs::home_dir().unwrap_or_default().join("Applications")] {
                add(name, base.join(format!("{name}.app/Contents/MacOS/{name}")));
            }
        }
    } else if cfg!(windows) {
        let bases: Vec<_> = ["ProgramFiles", "ProgramFiles(x86)", "LOCALAPPDATA"].iter().filter_map(std::env::var_os).map(PathBuf::from).collect();
        for (name, tail) in [
            ("Google Chrome", r"Google\Chrome\Application\chrome.exe"),
            ("Microsoft Edge", r"Microsoft\Edge\Application\msedge.exe"),
            ("Brave Browser", r"BraveSoftware\Brave-Browser\Application\brave.exe"),
            ("Chromium", r"Chromium\Application\chrome.exe"),
        ] {
            bases.iter().for_each(|b| add(name, b.join(tail)));
        }
    } else {
        let path = std::env::var_os("PATH").unwrap_or_default();
        for (name, file) in [
            ("Google Chrome", "google-chrome"),
            ("Google Chrome", "google-chrome-stable"),
            ("Microsoft Edge", "microsoft-edge"),
            ("Brave Browser", "brave-browser"),
            ("Chromium", "chromium"),
            ("Chromium", "chromium-browser"),
        ] {
            std::env::split_paths(&path).for_each(|d| add(name, d.join(file)));
        }
    }
    list
}
/// The browser from the settings, or the first one found.
pub fn choose(wanted: &str) -> Result<PathBuf> {
    if !wanted.is_empty() && Path::new(wanted).is_file() {
        return Ok(wanted.into());
    }
    find().into_iter().next().map(|b| b.path.into()).ok_or_else(|| "no-browser".into())
}
/// A browser from the Snap store may only write inside its own folder.
fn profile(browser: &Path, name: &str) -> PathBuf {
    let snap = std::fs::canonicalize(browser).is_ok_and(|p| p.starts_with("/snap") || p.ends_with("usr/bin/snap"));
    let base = if snap { dirs::home_dir().unwrap_or_default().join("snap/chromium/common/spareseat") } else { settings::data_dir().join("browser") };
    base.join(name)
}
fn command(browser: &Path, profile: &Path) -> Command {
    let mut c = Command::new(browser);
    c.arg(format!("--user-data-dir={}", profile.display()))
        .args(["--no-first-run", "--no-default-browser-check", "--disable-sync", "--hide-crash-restore-bubble"])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    // For machines that need more, such as a container without a sandbox.
    if let Ok(more) = std::env::var("SPARESEAT_BROWSER_ARGS") {
        c.args(more.split_whitespace());
    }
    c
}

/// Opens an ordinary window where the person signs in. Nothing controls or watches it.
pub fn sign_in(wanted: &str, page: &str) -> Result<()> {
    let browser = choose(wanted)?;
    let dir = profile(&browser, "account");
    std::fs::create_dir_all(&dir).map_err(|_| "save")?;
    command(&browser, &dir).args(["--new-window", page]).spawn().map(drop).map_err(|_| "browser".into())
}
/// Forgets every account and cookie of SpareSeat's own windows.
pub fn sign_out() -> Result<()> {
    let mut places = vec![settings::data_dir().join("browser")];
    if cfg!(target_os = "linux") {
        places.push(dirs::home_dir().unwrap_or_default().join("snap/chromium/common/spareseat"));
    }
    for p in places.into_iter().filter(|p| p.exists()) {
        std::fs::remove_dir_all(p).map_err(|_| "browser-open")?;
    }
    Ok(())
}

pub struct Look<'a> {
    pub account: bool,
    /// The picture that stands in for a camera.
    pub camera: Option<&'a Path>,
    /// The title of the tab that may be recorded without asking.
    pub tab: Option<&'a str>,
    pub size: (u32, u32),
    pub page: &'a str,
    /// A small window without tabs.
    pub app: bool,
}
pub struct Window {
    pub cdp: Cdp,
    pub target: String,
    pub page: String,
    child: Child,
}
impl Window {
    pub async fn open(browser: &Path, look: Look<'_>) -> Result<Window> {
        let dir = profile(browser, if look.account { "account" } else { "guest" });
        std::fs::create_dir_all(&dir).map_err(|_| "save")?;
        let port_file = dir.join("DevToolsActivePort");
        let _ = std::fs::remove_file(&port_file);
        let mut c = command(browser, &dir);
        c.args(["--remote-debugging-port=0", "--lang=en-US", "--accept-lang=en-US,en", "--autoplay-policy=no-user-gesture-required"])
            // The meeting must go on when other windows cover this one.
            .args(["--disable-backgrounding-occluded-windows", "--disable-renderer-backgrounding", "--disable-background-timer-throttling"])
            .arg(format!("--window-size={},{}", look.size.0, look.size.1))
            .env("LANGUAGE", "en_US")
            .kill_on_drop(true);
        if cfg!(target_os = "macos") {
            c.args(["-AppleLanguages", "(en-US)"]);
        }
        if let Some(t) = look.tab {
            c.arg(format!("--auto-select-tab-capture-source-by-title={t}"));
            // The guest has no camera and no microphone of its own, so nobody's room is ever shared.
            c.arg("--use-fake-device-for-media-stream=device-count=1");
            let quiet = dir.join("quiet.wav");
            silence(&quiet)?;
            c.arg(format!("--use-file-for-fake-audio-capture={}", quiet.display()));
            if let Some(p) = look.camera {
                c.arg(format!("--use-file-for-fake-video-capture={}", p.display()));
            }
        }
        c.arg(if look.app { format!("--app={}", look.page) } else { look.page.to_owned() });
        let mut child = c.spawn().map_err(|_| "browser")?;

        let mut address = None;
        for _ in 0..300 {
            tokio::time::sleep(Duration::from_millis(100)).await;
            if let Some((port, path)) = std::fs::read_to_string(&port_file).ok().and_then(|t| t.trim().split_once('\n').map(|(a, b)| (a.to_owned(), b.to_owned()))) {
                address = Some(format!("ws://127.0.0.1:{}{}", port.trim(), path.trim()));
                break;
            }
            // It hands over to a window that is open already, and that one does not listen to us.
            if matches!(child.try_wait(), Ok(Some(_))) {
                return Err("browser-open".into());
            }
        }
        let cdp = Cdp::connect(&address.ok_or("browser")?).await?;
        for _ in 0..50 {
            let t = cdp.call(None, "Target.getTargets", json!({})).await?;
            let page = t["targetInfos"].as_array().and_then(|l| l.iter().find(|t| t["type"] == "page" && !t["url"].as_str().unwrap_or("").starts_with("devtools")));
            if let Some(target) = page.and_then(|t| t["targetId"].as_str()) {
                let page = cdp.attach(target).await?;
                return Ok(Window { target: target.to_owned(), page, cdp, child });
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
        Err("browser".into())
    }
    /// Opens a second tab behind the first one.
    pub async fn tab(&self, url: &str) -> Result<String> {
        let t = self.cdp.call(None, "Target.createTarget", json!({ "url": url, "background": true })).await?;
        self.cdp.attach(t["targetId"].as_str().ok_or("browser")?).await
    }
    /// Makes the page inside the window this large, as far as the screen allows.
    pub async fn fit(&self, width: u32, height: u32) {
        let Ok(page) = self.cdp.eval(&self.page, "[innerWidth, innerHeight]", false).await else { return };
        let Ok(w) = self.cdp.call(None, "Browser.getWindowForTarget", json!({ "targetId": self.target })).await else { return };
        let (Some(pw), Some(ph), Some(ww), Some(wh)) = (page[0].as_i64(), page[1].as_i64(), w["bounds"]["width"].as_i64(), w["bounds"]["height"].as_i64()) else { return };
        let bounds = json!({ "width": ww + width as i64 - pw, "height": wh + height as i64 - ph });
        let _ = self.cdp.call(None, "Browser.setWindowBounds", json!({ "windowId": w["windowId"], "bounds": bounds })).await;
    }
    pub async fn show(&self) {
        let w = self.cdp.call(None, "Browser.getWindowForTarget", json!({ "targetId": self.target })).await;
        if let Ok(id) = w.map(|w| w["windowId"].clone()) {
            let _ = self.cdp.call(None, "Browser.setWindowBounds", json!({ "windowId": id, "bounds": { "windowState": "normal" } })).await;
        }
        let _ = self.cdp.call(Some(&self.page), "Page.bringToFront", json!({})).await;
    }
    pub async fn close(mut self) {
        let _ = self.cdp.call(None, "Browser.close", json!({})).await;
        if tokio::time::timeout(Duration::from_secs(5), self.child.wait()).await.is_err() {
            let _ = self.child.kill().await;
        }
    }
}
fn silence(file: &Path) -> Result<()> {
    let spec = hound::WavSpec { channels: 1, sample_rate: 48000, bits_per_sample: 16, sample_format: hound::SampleFormat::Int };
    let mut w = hound::WavWriter::create(file, spec).map_err(|_| "save")?;
    (0..48000).try_for_each(|_| w.write_sample(0i16)).and_then(|_| w.finalize()).map_err(|_| "save".into())
}
