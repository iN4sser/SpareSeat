//! One recording from start to end: open the window, ask to join, record, leave, write down.
use crate::{
    Result,
    browser::{self, Look, Window},
    export, hear, library, link, models, picture,
    relay::{Heard, Relay},
    settings, sound, token,
};
use serde_json::{Value, json};
use spareseat_shared::{Hand, Keep, Lang, Line, Live, Meeting, Phase, Platform, Settings, Source, text};
use std::{
    io::Write,
    path::Path,
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};
use tokio::sync::mpsc;

pub enum Event {
    Live(Live),
    Line(Line),
    /// What the meeting looks like right now, as JPEG.
    View(Vec<u8>),
    Done(Box<Meeting>),
    /// It ended before there was anything to keep.
    Failed(String),
}
pub type On = Arc<dyn Fn(Event) + Send + Sync>;

pub struct Order {
    /// The meeting to join. Nothing means the person's own screen.
    pub invite: Option<link::Invite>,
    pub title: String,
    pub lang: Lang,
}
#[derive(Clone, Debug, PartialEq)]
pub enum Cmd {
    Stop,
    Pause(bool),
    /// Takes the meeting out of SpareSeat into its browser window, and back.
    Show,
    Hand(Hand),
}
#[derive(Clone)]
pub struct Handle(mpsc::UnboundedSender<Cmd>);
impl Handle {
    pub fn send(&self, c: Cmd) {
        let _ = self.0.send(c);
    }
}

/// The name others see. It always says that this guest records.
pub fn guest_name(s: &Settings, lang: Lang) -> String {
    let base = if s.name.is_empty() { "SpareSeat" } else { &s.name };
    // Teams only takes letters, numbers, spaces and - ' . _ @
    let base: String = base.chars().filter(|c| c.is_alphanumeric() || " -'._@".contains(*c) || ('\u{064B}'..='\u{0652}').contains(c)).collect();
    format!("{} - {}", base.trim(), text::RECORDING_TAG.get(lang))
}

pub fn start(s: Settings, order: Order, on: On) -> Result<Handle> {
    // Mistakes that can be known now are told now.
    let invite = order.invite.clone();
    let program = browser::choose(&s.browser)?;
    std::fs::create_dir_all(&s.folder).map_err(|_| "folder")?;
    let (tx, cmds) = mpsc::unbounded_channel();
    tokio::spawn(async move {
        let live = Live { phase: Phase::Opening, platform: Some(invite.as_ref().map_or(Platform::Screen, |i| i.platform)), title: order.title.clone(), ..Default::default() };
        let mut run = Run {
            s,
            order,
            on: on.clone(),
            cmds,
            live,
            meeting: None,
            file: None,
            wav: None,
            channels: 1,
            samples: 0,
            cutter: Default::default(),
            writer: None,
            lines: Default::default(),
            voices: Default::default(),
            captions: Default::default(),
            speaker: String::new(),
            shown: None,
            marks: false,
            kept: 0.,
            loud: 0,
            over: false,
        };
        run.tell();
        let result = run.go(&program, invite).await;
        match (run.meeting.take(), result) {
            (Some(m), r) => run.wrap(m, r.err()).await,
            (None, Err(e)) => on(Event::Failed(e)),
            (None, Ok(())) => on(Event::Failed("cancelled".into())),
        }
        on(Event::Live(Live::default()));
    });
    Ok(Handle(tx))
}

struct Run {
    s: Settings,
    order: Order,
    on: On,
    cmds: mpsc::UnboundedReceiver<Cmd>,
    live: Live,
    meeting: Option<Meeting>,
    file: Option<std::fs::File>,
    wav: Option<sound::Wav>,
    channels: usize,
    samples: u64,
    cutter: hear::Cutter,
    writer: Option<hear::Writer>,
    lines: Arc<Mutex<Vec<Line>>>,
    voices: Arc<Mutex<hear::Voices>>,
    captions: hear::Captions,
    /// Whom the page marks as speaking right now, and whether it ever marked anyone.
    speaker: String,
    marks: bool,
    /// The newest caption at the last look.
    shown: Option<(String, String)>,
    /// When the names were last saved.
    kept: f32,
    /// The last moment with sound, in samples.
    loud: u64,
    /// The meeting ended by itself, so there is nothing to leave.
    over: bool,
}
impl Run {
    fn tell(&mut self) {
        self.live.seconds = self.now() as u32;
        self.live.behind = self.writer.as_ref().map_or(0, |w| w.behind());
        (self.on)(Event::Live(self.live.clone()));
    }
    fn phase(&mut self, p: Phase, note: &str) {
        if self.live.phase != p || self.live.note != note {
            (self.live.phase, self.live.note) = (p, note.into());
            self.tell();
        }
    }
    /// Seconds of recorded sound, which leaves out every pause.
    fn now(&self) -> f32 {
        self.samples as f32 / sound::RATE as f32
    }

    async fn go(&mut self, program: &Path, invite: Option<link::Invite>) -> Result<()> {
        let t = |x: spareseat_shared::Tx| x.get(self.order.lang);
        let setup = json!({
            "guest": invite.is_some(), "view": invite.is_some() && self.s.inside, "keep": self.s.keep, "format": self.s.format, "height": self.s.height, "fps": self.s.fps,
            "hear": self.s.hear, "microphone": invite.is_none() && self.s.microphone, "lang": self.order.lang.code(),
            "texts": { "ready": t(text::TAB_READY), "how": t(text::TAB_HOW), "choose": t(text::TAB_CHOOSE), "running": t(text::TAB_RUNNING),
                "keep": t(text::TAB_KEEP), "stop": t(text::STOP), "refused": t(text::TAB_REFUSED) },
        });
        match invite {
            None => {
                let mut relay = Relay::start(&setup).await?;
                let window = Window::open(program, Look { account: false, camera: None, tab: None, size: (560, 460), page: &relay.url, app: true, hidden: false, bare: false }).await?;
                self.phase(Phase::Help, "choose-screen");
                let r = self.record(&window, &mut relay, None).await;
                window.close().await;
                r
            }
            Some(i) => {
                let mark = format!("spareseat{}", token());
                let film = settings::data_dir().join("camera.y4m");
                if self.s.picture {
                    let to = film.clone();
                    tokio::task::spawn_blocking(move || picture::camera(&to)).await.map_err(|_| "picture")??;
                }
                let mut g = Guest { invite: i, mark, tab: String::new() };
                // Only without any window does a Mac leave the browser out of the Dock.
                let mut bare = self.s.inside && cfg!(target_os = "macos");
                let r = loop {
                    let camera = self.s.picture.then_some(film.as_path());
                    match self.attend(program, &setup, &mut g, camera, bare).await {
                        // The person wants to see the window, so the guest starts over in one.
                        Err(e) if e == "window" => bare = false,
                        r => break r,
                    }
                };
                let _ = std::fs::remove_file(film);
                r
            }
        }
    }

    async fn attend(&mut self, program: &Path, setup: &Value, g: &mut Guest, camera: Option<&Path>, bare: bool) -> Result<()> {
        let mut relay = Relay::start(setup).await?;
        // Room for the browser's own bars above the page.
        let size = (self.s.height * 16 / 9, self.s.height + if bare { 0 } else { 90 });
        let look = Look { account: self.s.signed_in, camera, tab: Some(&g.mark), size, page: "about:blank", app: false, hidden: self.s.inside, bare };
        let window = Window::open(program, look).await?;
        window.cdp.call(None, "Browser.grantPermissions", json!({ "permissions": ["audioCapture", "videoCapture"] })).await?;
        g.tab = window.tab(&relay.url).await?;
        window.fit(size.0, self.s.height).await;
        (self.live.window, self.live.bare) = (!bare, bare);
        if self.s.inside {
            match self.capture(&window, g, "look").await {
                // On a Mac a window only opens because the person asked for it.
                Ok(()) if cfg!(target_os = "macos") && !bare => {}
                Ok(()) => {
                    window.hide().await;
                    self.live.window = false;
                    eprintln!("out of sight: {}", bare || window.hidden());
                }
                // Without a picture the person needs the window itself.
                Err(e) => {
                    eprintln!("look: {e}");
                    if bare {
                        window.close().await;
                        return Err("window".into());
                    }
                }
            }
        }
        if self.live.window {
            window.show().await;
        }
        window.cdp.call(Some(&window.page), "Page.navigate", json!({ "url": g.invite.url })).await?;
        self.phase(Phase::Asking, "");
        let r = self.record(&window, &mut relay, Some(g)).await;
        if !self.over {
            // The second press answers "Leave meeting?".
            for _ in 0..2 {
                if let Ok(place) = window.cdp.eval(&window.page, include_str!("page/leave.js").trim(), false).await {
                    self.act(&window, &place).await;
                    tokio::time::sleep(Duration::from_millis(600)).await;
                }
            }
        }
        window.close().await;
        r
    }

    async fn record(&mut self, window: &Window, relay: &mut Relay, guest: Option<&Guest>) -> Result<()> {
        let mut tick = tokio::time::interval(Duration::from_millis(600));
        tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
        let (opened, mut lobby, mut alone, mut stopping) = (Instant::now(), None::<Instant>, None::<f32>, None::<Instant>);
        let (mut tries, mut blind, mut shown, mut captured) = (0, 0, false, false);
        let look = include_str!("page/guest.js").trim();
        // The person is pressing something, so the guest keeps its hands off.
        let mut touched = None::<Instant>;
        loop {
            let mut leave = false;
            tokio::select! {
                c = self.cmds.recv() => match c.unwrap_or(Cmd::Stop) {
                    Cmd::Show if self.live.window && self.s.inside && guest.is_some() => {
                        window.hide().await;
                        self.live.window = false;
                        self.tell();
                    }
                    Cmd::Show if window.bare => {
                        // Starting over would tear a running recording apart.
                        if self.meeting.is_none() && stopping.is_none() {
                            return Err("window".into());
                        }
                    }
                    Cmd::Show => {
                        window.show().await;
                        self.live.window = true;
                        self.tell();
                    }
                    Cmd::Hand(h) => {
                        if h.kind != "move" {
                            touched = Some(Instant::now());
                            relay.say("quick");
                        }
                        self.hand(window, h).await;
                    }
                    Cmd::Pause(on) if self.meeting.is_some() && stopping.is_none() => {
                        relay.say(if on { "pause" } else { "resume" });
                        self.phase(if on { Phase::Paused } else { Phase::Recording }, "");
                    }
                    Cmd::Pause(_) => {}
                    Cmd::Stop if self.meeting.is_none() => return Err("cancelled".into()),
                    Cmd::Stop => leave = true,
                },
                h = relay.heard.recv() => match h {
                    Some(Heard::File(b)) => {
                        // A slow computer may need a while for the end of the video.
                        if let Some(s) = &mut stopping {
                            *s = Instant::now();
                        }
                        if let Some(f) = &mut self.file && f.write_all(&b).is_err() {
                            relay.say("stop");
                            self.file = None;
                            return Err("disk".into());
                        }
                    }
                    Some(Heard::Sound(s)) => self.sound(&s),
                    Some(Heard::View(b)) => (self.on)(Event::View(b.to_vec())),
                    Some(Heard::Said(v)) => match v["t"].as_str() {
                        Some("started") => self.begin(&v)?,
                        Some("finished") => return Ok(()),
                        Some("ended") => leave = true,
                        Some("trouble") => return Err("capture".into()),
                        _ => {}
                    },
                    Some(Heard::Gone) | None => return if self.meeting.is_some() { Ok(()) } else { Err("closed".into()) },
                },
                _ = tick.tick() => {
                    if window.cdp.closed() {
                        return if self.meeting.is_some() { Ok(()) } else { Err("closed".into()) };
                    }
                    // Small windows of the browser's own may have come up since.
                    if guest.is_some() && !self.live.window && cfg!(windows) {
                        window.hide().await;
                    }
                    if stopping.is_some_and(|s| s.elapsed() > Duration::from_secs(20)) {
                        return Ok(());
                    }
                    let limit = self.s.max_hours as f32 * 3600.;
                    let still = (self.samples - self.loud) as f32 / sound::RATE as f32;
                    leave = self.meeting.is_some() && (self.now() > limit || (self.s.quiet_minutes > 0 && still > self.s.quiet_minutes as f32 * 60.));
                    if let Some(g) = guest.as_ref().filter(|_| stopping.is_none()) {
                        let wants_captions = self.s.transcribe && (self.s.names || self.s.source == Source::Captions);
                        let o = json!({ "platform": g.invite.platform, "name": guest_name(&self.s, self.order.lang), "passcode": g.invite.passcode, "picture": self.s.picture, "captions": wants_captions });
                        match window.cdp.eval(&window.page, &format!("{look}({o})"), false).await {
                            Ok(v) => {
                                if self.meeting.is_none() { eprintln!("DIAG {:?} {}", opened.elapsed(), v["phase"]); }
                                blind = 0;
                                if touched.is_none_or(|t| t.elapsed() > Duration::from_secs(4)) {
                                    self.act(window, &v["act"]).await;
                                }
                                match v["phase"].as_str().unwrap_or("") {
                                    // Recording already, and its first message is on the way. A second start would double the sound.
                                    "inside" if self.meeting.is_none() && captured => {}
                                    "inside" if self.meeting.is_none() => {
                                        if self.order.title.is_empty() {
                                            self.live.title = v["title"].as_str().unwrap_or("").to_owned();
                                        }
                                        match self.capture(window, g, "begin").await {
                                            Ok(()) => captured = true,
                                            Err(e) if tries >= 4 => { eprintln!("capture: {e}"); return Err("capture".into()) }
                                            Err(e) => {
                                                eprintln!("capture: {e}");
                                                tries += if e.starts_with("no answer") { 4 } else { 1 };
                                            }
                                        }
                                    }
                                    "inside" => {
                                        self.read(&v);
                                        // Only the guest itself is left.
                                        if self.live.people == Some(1) && self.s.alone_minutes > 0 {
                                            let since = *alone.get_or_insert(self.now());
                                            leave |= self.now() - since > self.s.alone_minutes as f32 * 60.;
                                        } else {
                                            alone = None;
                                        }
                                    }
                                    "over" => {
                                        self.over = true;
                                        leave = true;
                                    }
                                    "failed" if self.meeting.is_some() => leave = true,
                                    "failed" => return Err(v["note"].as_str().unwrap_or("unknown").into()),
                                    "lobby" if self.meeting.is_none() => {
                                        let since = *lobby.get_or_insert_with(Instant::now);
                                        if since.elapsed().as_secs() > self.s.lobby_minutes as u64 * 60 {
                                            return Err("lobby".into());
                                        }
                                        self.phase(Phase::Lobby, "");
                                    }
                                    "help" if self.meeting.is_none() => {
                                        self.phase(Phase::Help, v["note"].as_str().unwrap_or(""));
                                        if !std::mem::replace(&mut shown, true) && self.live.window {
                                            window.show().await;
                                        }
                                    }
                                    "asking" if self.meeting.is_none() => {
                                        // Nothing to press for a while means that a person has to look.
                                        let stuck = opened.elapsed() > Duration::from_secs(75) && lobby.is_none();
                                        self.phase(if stuck { Phase::Help } else { Phase::Asking }, if stuck { "stuck" } else { "" });
                                    }
                                    _ => {}
                                }
                            }
                            Err(e) if e == "closed" => continue,
                            // The page is on its way to the next one.
                            Err(e) => {
                                eprintln!("DIAG blind {e}");
                                blind += 1;
                                if blind == 50 { eprintln!("page: {e}"); }
                            }
                        }
                        if self.meeting.is_none() && opened.elapsed().as_secs() > self.s.lobby_minutes as u64 * 60 + 600 {
                            return Err("lobby".into());
                        }
                    }
                    if self.meeting.is_some() {
                        self.tell();
                    }
                }
            }
            if leave && stopping.is_none() {
                if self.meeting.is_none() {
                    return Err("closed".into());
                }
                relay.say("stop");
                stopping = Some(Instant::now());
            }
        }
    }
    /// Presses or types what the look at the page asked for, the way a mouse and a keyboard would.
    async fn act(&self, window: &Window, act: &Value) {
        let (Some(x), Some(y)) = (act["x"].as_f64(), act["y"].as_f64()) else { return };
        for (kind, buttons) in [("mouseMoved", 0), ("mousePressed", 1), ("mouseReleased", 0)] {
            let button = if kind == "mouseMoved" { "none" } else { "left" };
            let clicks = if act["text"].is_string() { 3 } else { 1 };
            let p = json!({ "type": kind, "x": x, "y": y, "button": button, "buttons": buttons, "clickCount": clicks });
            let _ = window.cdp.call(Some(&window.page), "Input.dispatchMouseEvent", p).await;
        }
        if let Some(t) = act["text"].as_str() {
            let _ = window.cdp.call(Some(&window.page), "Input.insertText", json!({ "text": t })).await;
        }
    }
    /// Passes on what the person does on the picture of the meeting.
    async fn hand(&self, window: &Window, h: Hand) {
        let call = |what, p| window.cdp.call(Some(&window.page), what, p);
        let kind = match h.kind.as_str() {
            "move" => "mouseMoved",
            "down" => "mousePressed",
            "up" => "mouseReleased",
            "wheel" => "mouseWheel",
            "keydown" | "keyup" => {
                let command = h.with & 6 != 0;
                let text = match h.key.as_str() {
                    "Enter" => "\r",
                    k if k.chars().count() == 1 && !command => k,
                    _ => "",
                };
                let kind = if h.kind == "keyup" { "keyUp" } else if text.is_empty() { "rawKeyDown" } else { "keyDown" };
                let mut p = json!({ "type": kind, "key": h.key, "code": h.code, "windowsVirtualKeyCode": h.number, "modifiers": h.with });
                if kind == "keyDown" {
                    p["text"] = text.into();
                }
                let known = [("a", "selectAll"), ("c", "copy"), ("v", "paste"), ("x", "cut"), ("z", "undo")];
                if kind == "rawKeyDown" && command && let Some(c) = known.iter().find(|c| c.0 == h.key.to_lowercase()) {
                    p["commands"] = json!([c.1]);
                }
                let _ = call("Input.dispatchKeyEvent", p).await;
                return;
            }
            _ => return,
        };
        let Ok(size) = window.cdp.eval(&window.page, "[innerWidth, innerHeight]", false).await else { return };
        let (Some(wide), Some(high)) = (size[0].as_f64(), size[1].as_f64()) else { return };
        let press = matches!(kind, "mousePressed" | "mouseReleased");
        let mut p = json!({ "type": kind, "x": h.x.clamp(0., 1.) * wide, "y": h.y.clamp(0., 1.) * high, "button": if press { "left" } else { "none" }, "modifiers": h.with });
        if press {
            p["buttons"] = json!((kind == "mousePressed") as u8);
            p["clickCount"] = json!(h.clicks.clamp(1, 3));
        } else if kind == "mouseWheel" {
            p["deltaX"] = json!(0);
            p["deltaY"] = json!(h.by);
        }
        let _ = call("Input.dispatchMouseEvent", p).await;
    }
    /// The browser may only record the tab with our mark in its title, so the meeting wears it for a moment.
    async fn capture(&mut self, window: &Window, g: &Guest, what: &str) -> Result<()> {
        // The recorder's tab may still be loading.
        for _ in 0..50 {
            if window.cdp.eval(&g.tab, "typeof look", false).await.is_ok_and(|t| t == "function") {
                break;
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
        let old = window.cdp.eval(&window.page, &format!("(()=>{{const t=document.title;document.title={:?};return t}})()", g.mark), false).await?;
        tokio::time::sleep(Duration::from_millis(250)).await;
        // Chrome on a Mac only lets the tab in front ask for a recording.
        if cfg!(target_os = "macos") {
            window.cdp.call(Some(&g.tab), "Page.bringToFront", json!({})).await?;
        }
        let t0 = Instant::now();
        let begin = format!("{what}().then(()=>'ok',e=>stage+': '+e)");
        let begin = window.cdp.eval(&g.tab, &begin, true);
        let r = tokio::time::timeout(Duration::from_secs(20), begin).await;
        if cfg!(target_os = "macos") {
            let _ = window.cdp.call(Some(&window.page), "Page.bringToFront", json!({})).await;
        }
        let _ = window.cdp.eval(&window.page, &format!("document.title={old}"), false).await;
        eprintln!("DIAG {what} took {:?}: {r:?} {:?}", t0.elapsed(), window.cdp.eval(&g.tab, "JSON.stringify(marks)+ws.readyState", false).await);
        let Ok(r) = r else {
            let stage = window.cdp.eval(&g.tab, "stage", false).await.unwrap_or_default();
            return Err(format!("no answer at {stage}"));
        };
        match r?.as_str() {
            Some("ok") => Ok(()),
            e => Err(e.unwrap_or("unknown").to_owned()),
        }
    }
    /// The first moment of the recording: files are made and the writer wakes up.
    fn begin(&mut self, v: &Value) -> Result<()> {
        if self.meeting.is_some() {
            return Ok(());
        }
        let platform = self.live.platform.unwrap_or(Platform::Screen);
        let title = if self.order.title.is_empty() { self.live.title.clone() } else { self.order.title.clone() };
        let mut m = library::new(&self.s, &title, platform);
        self.live.title = m.title.clone();
        std::fs::create_dir_all(&m.folder).map_err(|_| "folder")?;
        if self.s.keep != Keep::Text {
            let kind = v["type"].as_str().unwrap_or("");
            let end = if kind.starts_with("audio/mp4") { "m4a" } else if kind.contains("mp4") { "mp4" } else { "webm" };
            let path = Path::new(&m.folder).join(format!("{}.{end}", m.stem));
            self.file = Some(std::fs::File::create(&path).map_err(|_| "folder")?);
            m.video = Some(path.to_string_lossy().into_owned());
        }
        self.channels = v["channels"].as_u64().unwrap_or(1).clamp(1, 2) as usize;
        let wav = library::sound_file(&m.id);
        self.wav = Some(sound::wav(&wav, self.channels as u16)?);
        m.sound = Some(wav.to_string_lossy().into_owned());
        m.me = if self.s.name.is_empty() { text::ME.get(self.order.lang).to_owned() } else { self.s.name.clone() };
        self.voices.lock().unwrap().me = m.me.clone();
        if library::listens(&self.s) {
            match models::ready(&self.s.model) {
                Some(model) => {
                    let (lines, voices, on) = (self.lines.clone(), self.voices.clone(), self.on.clone());
                    self.writer = Some(hear::Writer::start(&model, hear::Way { live: true, ..hear::Way::new(&self.s) }, move |a, b, text| {
                        let line = Line { start: a, end: b, who: voices.lock().unwrap().who(a, b), text };
                        lines.lock().unwrap().push(line.clone());
                        on(Event::Line(line));
                    }));
                }
                None => m.trouble = Some("no-model".into()),
            }
        }
        // Kept from the first second, so a crash loses nothing that was recorded.
        library::save(&m)?;
        self.meeting = Some(m);
        self.phase(Phase::Recording, if v["sound"] == false { "no-meeting-sound" } else { "" });
        Ok(())
    }
    fn sound(&mut self, s: &[i16]) {
        if let Some(w) = &mut self.wav {
            let _ = s.iter().try_for_each(|x| w.write_sample(*x));
        }
        let mono = hear::mix(s, self.channels);
        self.samples += mono.len() as u64;
        let level = (mono.iter().map(|x| x * x).sum::<f32>() / mono.len().max(1) as f32).sqrt();
        self.live.level = level.max(self.live.level * 0.6);
        if level > 0.004 {
            self.loud = self.samples;
        }
        self.voices.lock().unwrap().hear(s, self.channels);
        if let Some(w) = &self.writer {
            let mut pieces = vec![];
            self.cutter.push(&mono, &mut pieces);
            w.add(pieces);
        }
    }
    /// Captions, names and the number of people on the page.
    fn read(&mut self, v: &Value) {
        self.live.people = v["people"].as_u64().map(|n| n as u32);
        if !self.s.transcribe {
            return;
        }
        let now = self.now();
        let shown: Vec<(String, String)> = v["lines"].as_array().into_iter().flatten().map(|l| (l["who"].as_str().unwrap_or("").to_owned(), l["text"].as_str().unwrap_or("").to_owned())).collect();
        // Two can speak at once. Whoever spoke already stays the speaker.
        let marked: Vec<&str> = v["speaking"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
        let speaker = marked.iter().find(|n| **n == self.speaker).or(marked.first()).map(|n| (*n).to_owned());
        self.marks |= speaker.is_some();
        self.speaker = speaker.clone().unwrap_or_default();
        let shown: Vec<_> = shown.into_iter().map(|(w, t)| (if w.is_empty() { self.speaker.clone() } else { w }, t)).collect();
        let last = shown.last().filter(|s| !s.0.is_empty()).cloned();
        let grew = last.is_some() && last != self.shown;
        self.shown = last.clone();
        if self.s.names {
            let mut voices = self.voices.lock().unwrap();
            // The mark on the page is on time, captions come a little after the voice.
            if let Some(name) = speaker {
                voices.show(now - 0.8, now, &name);
            } else if let Some((name, _)) = last.filter(|_| grew && !self.marks) {
                voices.show(now - 1.8, now - 0.6, &name);
            } else if let Some(name) = v["only"].as_str().filter(|_| !self.marks && self.shown.is_none()) {
                voices.show(now - 0.8, now, name);
            }
            // Kept now and then, so a crash loses no names either.
            if let Some(m) = self.meeting.as_mut().filter(|_| now - self.kept > 20.) {
                self.kept = now;
                m.turns = voices.turns.clone();
                library::follow(m);
                let _ = library::save(m);
            }
        }
        if self.s.source == Source::Captions {
            let done = self.captions.see(now, &shown);
            self.keep_lines(done);
        }
    }
    fn keep_lines(&mut self, done: Vec<Line>) {
        for mut l in done {
            if !self.s.names {
                l.who.clear();
            }
            self.lines.lock().unwrap().push(l.clone());
            (self.on)(Event::Line(l));
        }
    }
    /// Closes the files, waits for the last words and saves everything.
    async fn wrap(&mut self, mut m: Meeting, error: Option<String>) {
        self.phase(Phase::Writing, "");
        self.live.level = 0.;
        self.file = None;
        if let Some(w) = self.wav.take() {
            let _ = w.finalize();
        }
        library::follow(&mut m);
        m.seconds = self.now() as u32;
        m.trouble = error.or(m.trouble);
        if let Some(v) = m.video.clone().filter(|v| v.ends_with(".webm")) {
            let _ = sound::add_length(Path::new(&v), self.now());
        }
        m.turns = self.voices.lock().unwrap().turns.clone();
        let left = self.captions.finish();
        self.keep_lines(left);
        let _ = library::save(&m);
        if let Some(mut w) = self.writer.take() {
            let mut pieces = vec![];
            self.cutter.finish(&mut pieces);
            w.add(pieces);
            w.close();
            while !w.done() {
                self.live.behind = w.behind();
                (self.on)(Event::Live(Live { seconds: m.seconds, ..self.live.clone() }));
                // A second press on Stop keeps the lines there are.
                if let Ok(Some(Cmd::Stop)) = tokio::time::timeout(Duration::from_millis(400), self.cmds.recv()).await {
                    w.stop();
                }
            }
            match w.finish() {
                Ok(spoken) => m.spoken = spoken,
                Err(e) if e == "cancelled" => m.trouble = Some("unfinished".into()),
                Err(e) => m.trouble = Some(e),
            }
        }
        library::follow(&mut m);
        m.lines = self.lines.lock().unwrap().clone();
        m.lines.sort_by(|a, b| a.start.total_cmp(&b.start));
        if m.lines.is_empty() && self.s.transcribe && m.trouble.is_none() {
            m.trouble = Some(if self.s.source == Source::Captions { "no-captions" } else { "no-speech" }.into());
        }
        // Without lines the sound is all there is, so it stays.
        if !self.s.keep_sound && (!m.lines.is_empty() || !self.s.transcribe) {
            let _ = std::fs::remove_file(library::sound_file(&m.id));
            m.sound = None;
        }
        if let Err(e) = library::save(&m).and(export::all(&m, &self.s)) {
            m.trouble = Some(e);
        }
        (self.on)(Event::Done(Box::new(m)));
    }
}
struct Guest {
    invite: link::Invite,
    /// The title that the browser is allowed to record.
    mark: String,
    /// The recorder's own tab.
    tab: String,
}
