//! Finds the person's Chrome, Edge, Brave or Chromium and opens SpareSeat's own window in it.
use crate::{Result, away, cdp::Cdp, settings};
use serde_json::json;
pub use spareseat_shared::Browser;
use std::{
    path::{Path, PathBuf},
    process::Stdio,
    time::{Duration, Instant},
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
        .args(["--no-first-run", "--no-default-browser-check", "--disable-sync", "--disable-background-mode", "--hide-crash-restore-bubble"])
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
    std::fs::create_dir_all(&dir).map_err(|e| settings::lost(&dir, e))?;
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
    /// The person does not want to see this window.
    pub hidden: bool,
    /// The browser runs without any window at all, and tells the sites so.
    pub bare: bool,
}
pub struct Window {
    pub cdp: Cdp,
    pub target: String,
    pub page: String,
    child: Child,
    /// The browser's own process. It may not be the one that was started.
    pid: u32,
    pub bare: bool,
}
impl Window {
    pub async fn open(browser: &Path, look: Look<'_>) -> Result<Window> {
        if look.account {
            return Window::with(browser, &look, "account").await;
        }
        // A guest has nothing to keep. If a browser that we cannot reach holds its folder, the next one does.
        let mut last = String::new();
        for name in ["guest", "guest-2", "guest-3"] {
            match Window::with(browser, &look, name).await {
                Err(e) if e.starts_with("browser-open") => last = e,
                r => return r,
            }
        }
        Err(last)
    }
    /// A browser without a window that does some work on a page of ours.
    pub async fn worker(browser: &Path, page: &str) -> Result<Window> {
        Window::with(browser, &Look { account: false, camera: None, tab: None, size: (800, 600), page, app: false, hidden: true, bare: true }, "worker").await
    }
    async fn with(browser: &Path, look: &Look<'_>, name: &str) -> Result<Window> {
        let dir = profile(browser, name);
        std::fs::create_dir_all(&dir).map_err(|e| settings::lost(&dir, e))?;
        let port_file = dir.join("DevToolsActivePort");
        // A window of ours that a crash left behind would keep the new one from opening.
        if let Some(old) = address(&port_file)
            && let Ok(Ok(old)) = tokio::time::timeout(Duration::from_secs(3), Cdp::connect(&old)).await
        {
            shut(&old).await;
        }
        let _ = std::fs::remove_file(&port_file);
        let mut c = command(browser, &dir);
        c.args(["--remote-debugging-port=0", "--lang=en-US", "--accept-lang=en-US,en", "--autoplay-policy=no-user-gesture-required"])
            // The meeting must go on when other windows cover this one.
            .args(["--disable-backgrounding-occluded-windows", "--disable-renderer-backgrounding", "--disable-background-timer-throttling"])
            .arg(format!("--window-size={},{}", look.size.0, look.size.1))
            .env("LANGUAGE", "en_US")
            .kill_on_drop(true);
        if look.hidden && !cfg!(target_os = "macos") {
            c.arg("--window-position=-30000,-30000");
        }
        if look.hidden && cfg!(target_os = "linux") && std::env::var_os("DISPLAY").is_some() {
            // Only the older window system lets SpareSeat take the window away.
            c.arg("--ozone-platform=x11");
        }
        if look.bare {
            c.arg("--headless=new");
        } else if cfg!(target_os = "macos") {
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

        let (mut found, mut gone) = (None, None::<Instant>);
        for _ in 0..1200 {
            tokio::time::sleep(Duration::from_millis(25)).await;
            // From its first moment on, so it does not flash up. A Mac asks for the tab in front first.
            if look.hidden && !cfg!(target_os = "macos") {
                away::put(child.id().unwrap_or(0));
            }
            found = address(&port_file);
            if found.is_some() {
                break;
            }
            // On Windows the browser may start itself anew, without administrator rights or after an update, and this
            // process ends. If nothing follows, it handed over to a window that was open and does not listen to us.
            if let Ok(Some(end)) = child.try_wait()
                && gone.get_or_insert_with(Instant::now).elapsed() > Duration::from_secs(8)
            {
                return Err(format!("browser-open|{}: {end}", browser.display()));
            }
        }
        let cdp = Cdp::connect(&found.ok_or("browser")?).await?;
        let all = cdp.call(None, "SystemInfo.getProcessInfo", json!({})).await.unwrap_or_default();
        let main = all["processInfo"].as_array().and_then(|l| l.iter().find(|p| p["type"] == "browser")?["id"].as_u64());
        let pid = main.map_or(child.id().unwrap_or(0), |p| p as u32);
        if look.hidden && !cfg!(target_os = "macos") {
            away::put(pid);
        }
        for _ in 0..50 {
            let t = cdp.call(None, "Target.getTargets", json!({})).await?;
            let page = t["targetInfos"].as_array().and_then(|l| l.iter().find(|t| t["type"] == "page" && !t["url"].as_str().unwrap_or("").starts_with("devtools")));
            if let Some(target) = page.and_then(|t| t["targetId"].as_str()) {
                let page = cdp.attach(target).await?;
                return Ok(Window { target: target.to_owned(), page, cdp, child, pid, bare: look.bare });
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
    /// Puts the window out of sight. A recorded tab goes on drawing.
    pub async fn hide(&self) {
        if self.bare {
            return;
        }
        away::put(self.pid);
        if cfg!(target_os = "linux") && !away::is_put(self.pid) {
            // A desktop that lets nobody touch windows can at least make it small.
            self.state("minimized").await;
        }
    }
    pub async fn show(&self) {
        away::bring(self.pid);
        self.state("normal").await;
        let _ = self.cdp.call(Some(&self.page), "Page.bringToFront", json!({})).await;
    }
    pub fn hidden(&self) -> bool {
        away::is_put(self.pid)
    }
    async fn state(&self, state: &str) {
        let w = self.cdp.call(None, "Browser.getWindowForTarget", json!({ "targetId": self.target })).await;
        if let Ok(id) = w.map(|w| w["windowId"].clone()) {
            let _ = self.cdp.call(None, "Browser.setWindowBounds", json!({ "windowId": id, "bounds": { "windowState": state } })).await;
        }
    }
    pub async fn close(mut self) {
        shut(&self.cdp).await;
        if tokio::time::timeout(Duration::from_secs(5), self.child.wait()).await.is_err() {
            let _ = self.child.kill().await;
        }
    }
}
/// Where a running browser listens. It writes this file once it is ready.
fn address(file: &Path) -> Option<String> {
    let text = std::fs::read_to_string(file).ok()?;
    let (port, path) = text.trim().split_once('\n')?;
    Some(format!("ws://127.0.0.1:{}{}", port.trim(), path.trim()))
}
/// Closes a browser and waits until it is gone, because it may not be a process of ours.
async fn shut(cdp: &Cdp) {
    let _ = cdp.call(None, "Browser.close", json!({})).await;
    for _ in 0..50 {
        if cdp.closed() {
            // It still puts its files away for a moment.
            tokio::time::sleep(Duration::from_millis(500)).await;
            return;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
}
fn silence(file: &Path) -> Result<()> {
    let spec = hound::WavSpec { channels: 1, sample_rate: 48000, bits_per_sample: 16, sample_format: hound::SampleFormat::Int };
    let mut w = hound::WavWriter::create(file, spec).map_err(|e| settings::lost(file, e))?;
    (0..48000).try_for_each(|_| w.write_sample(0i16)).and_then(|_| w.finalize()).map_err(|e| settings::lost(file, e))
}
