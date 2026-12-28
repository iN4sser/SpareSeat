use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Platform {
    Teams,
    Meet,
    Zoom,
    /// The person's own screen.
    Screen,
    /// A file that was made somewhere else.
    File,
}
impl Platform {
    pub fn name(self) -> &'static str {
        match self {
            Platform::Teams => "Microsoft Teams",
            Platform::Meet => "Google Meet",
            Platform::Zoom => "Zoom",
            Platform::Screen => "Screen",
            Platform::File => "File",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Keep {
    Video,
    Sound,
    Text,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Source {
    /// Speech is turned into text on this computer.
    Computer,
    /// The captions that the meeting itself shows.
    Captions,
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    // The guest
    pub name: String,
    pub picture: bool,
    pub signed_in: bool,
    // Joining and leaving
    pub browser: String,
    pub lobby_minutes: u32,
    pub alone_minutes: u32,
    pub quiet_minutes: u32,
    pub max_hours: u32,
    pub hear: bool,
    /// Show the meeting inside SpareSeat instead of in a browser window.
    pub inside: bool,
    // Recording
    pub keep: Keep,
    pub height: u32,
    pub fps: u32,
    pub format: String,
    pub folder: String,
    pub file_name: String,
    pub own_folder: bool,
    pub microphone: bool,
    // Transcript
    pub transcribe: bool,
    pub source: Source,
    pub model: String,
    pub spoken: String,
    pub translate: bool,
    pub names: bool,
    pub stamps: bool,
    pub exports: Vec<String>,
    pub threads: u32,
    pub hints: String,
    pub keep_sound: bool,
    // The app
    pub lang: String,
    pub theme: String,
    pub updates: bool,
    pub notify: bool,
    pub welcomed: bool,
}
impl Default for Settings {
    fn default() -> Self {
        Settings {
            name: String::new(),
            picture: true,
            signed_in: false,
            browser: String::new(),
            lobby_minutes: 10,
            alone_minutes: 3,
            quiet_minutes: 15,
            max_hours: 4,
            hear: false,
            inside: true,
            keep: Keep::Video,
            height: 1080,
            fps: 15,
            format: "mp4".into(),
            folder: String::new(),
            file_name: "{date} {time} {title}".into(),
            own_folder: true,
            microphone: true,
            transcribe: true,
            source: Source::Computer,
            model: String::new(),
            spoken: "auto".into(),
            translate: false,
            names: true,
            stamps: true,
            exports: vec!["txt".into(), "srt".into()],
            threads: 0,
            hints: String::new(),
            keep_sound: true,
            lang: "auto".into(),
            theme: "dark".into(),
            updates: true,
            notify: true,
            welcomed: false,
        }
    }
}
pub const EXPORTS: [&str; 6] = ["txt", "md", "srt", "vtt", "html", "json"];

/// A meeting that is still to come.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Plan {
    pub id: String,
    pub link: String,
    pub title: String,
    pub platform: Platform,
    /// Seconds since 1970.
    pub at: i64,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Phase {
    #[default]
    Idle,
    Opening,
    /// Filling in the name and asking to join.
    Asking,
    Lobby,
    /// The meeting wants something that only a person can do in the window.
    Help,
    Recording,
    Paused,
    /// The recording is over, the text is not finished.
    Writing,
}
#[derive(Clone, PartialEq, Debug, Default, Serialize, Deserialize)]
pub struct Live {
    pub phase: Phase,
    pub platform: Option<Platform>,
    pub title: String,
    pub seconds: u32,
    pub level: f32,
    pub people: Option<u32>,
    /// Seconds of speech that still wait to be written.
    pub behind: u32,
    /// Why help is needed, as a code for `text::error`.
    pub note: String,
    /// The meeting's own browser window can be seen.
    pub window: bool,
    /// The browser runs without any window, so there is none to open while it records.
    pub bare: bool,
}
/// What the person does on the picture of the meeting. Places go from 0 to 1.
#[derive(Clone, PartialEq, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Hand {
    /// move, down, up, wheel, keydown or keyup.
    pub kind: String,
    pub x: f64,
    pub y: f64,
    /// How far the wheel turned.
    pub by: f64,
    pub clicks: u32,
    pub key: String,
    pub code: String,
    pub number: u32,
    /// Alt 1, Control 2, Command 4, Shift 8.
    pub with: u32,
}

#[derive(Clone, PartialEq, Debug, Default, Serialize, Deserialize)]
pub struct Line {
    pub start: f32,
    pub end: f32,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub who: String,
    pub text: String,
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Meeting {
    pub id: String,
    pub title: String,
    pub platform: Platform,
    /// Seconds since 1970, and the local time at that moment as text.
    pub at: i64,
    pub when: String,
    pub seconds: u32,
    pub folder: String,
    /// The start of every file name of this meeting.
    pub stem: String,
    #[serde(default)]
    pub video: Option<String>,
    /// A smaller copy of the video, and the bytes of both.
    #[serde(default)]
    pub small: Option<String>,
    #[serde(default)]
    pub sizes: [u64; 2],
    #[serde(default)]
    pub sound: Option<String>,
    #[serde(default)]
    pub spoken: String,
    #[serde(default)]
    pub lines: Vec<Line>,
    /// Who the meeting showed as speaking, kept so that the text can be written again with names.
    #[serde(default)]
    pub turns: Vec<Turn>,
    /// The name of the person at this computer's microphone.
    #[serde(default)]
    pub me: String,
    /// What went wrong, as a code.
    #[serde(default)]
    pub trouble: Option<String>,
}
/// Somebody speaks, from one second to another.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Turn {
    pub from: f32,
    pub to: f32,
    pub who: String,
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Model {
    pub id: String,
    pub bytes: u64,
    pub ready: bool,
    /// The one that fits this computer.
    pub advised: bool,
}
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Browser {
    pub name: String,
    pub path: String,
}
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Start {
    pub settings: Settings,
    pub version: String,
    pub system: String,
    pub locale: String,
    pub browsers: Vec<Browser>,
    pub models: Vec<Model>,
    pub plans: Vec<Plan>,
    pub live: Live,
    /// Lines of a recording that runs already.
    pub lines: Vec<Line>,
    pub picture: Option<String>,
}
#[derive(Clone, PartialEq, Debug, Default, Serialize, Deserialize)]
pub struct Step {
    pub id: String,
    pub progress: f32,
}
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Release {
    pub version: String,
    pub notes: String,
    pub automatic: bool,
}
