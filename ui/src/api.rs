//! Calls into the desktop app, and what every page shares.
use leptos::prelude::*;
use serde::{Serialize, de::DeserializeOwned};
use spareseat_shared::{Lang, Tx, text, wire};
use std::collections::BTreeMap;
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = ["window", "__TAURI__", "core"], catch)]
    async fn invoke(cmd: &str, args: JsValue) -> Result<JsValue, JsValue>;
    #[wasm_bindgen(js_namespace = ["window", "__TAURI__", "core"], js_name = convertFileSrc, catch)]
    fn convert(path: &str) -> Result<JsValue, JsValue>;
    #[wasm_bindgen(js_namespace = ["window", "__TAURI__", "event"], js_name = listen, catch)]
    async fn listen_js(event: &str, f: &Closure<dyn FnMut(JsValue)>) -> Result<JsValue, JsValue>;
}
/// Calls a command of the app. Errors are codes for `text::error`.
pub async fn call<T: DeserializeOwned>(cmd: &str, args: impl Serialize) -> Result<T, String> {
    let s = serde_wasm_bindgen::Serializer::json_compatible();
    let args = args.serialize(&s).map_err(|_| "unknown")?;
    let value = invoke(cmd, args).await.map_err(|e| e.as_string().unwrap_or("unknown".into()))?;
    serde_wasm_bindgen::from_value(value).map_err(|_| "unknown".into())
}
#[macro_export]
macro_rules! args {
    ($($k:ident: $v:expr),* $(,)?) => { serde_json::json!({ $(stringify!($k): $v),* }) };
}
/// Listens for the whole life of the app.
pub fn listen<T: DeserializeOwned + 'static>(event: &'static str, mut f: impl FnMut(T) + 'static) {
    let c = Closure::<dyn FnMut(JsValue)>::new(move |e: JsValue| {
        let p = js_sys::Reflect::get(&e, &"payload".into()).unwrap_or_default();
        if let Ok(v) = serde_wasm_bindgen::from_value(p) {
            f(v)
        }
    });
    spawn(async move {
        let _ = listen_js(event, &c).await;
        c.forget();
    });
}
pub fn spawn(f: impl Future<Output = ()> + 'static) {
    leptos::task::spawn_local(f)
}
pub async fn wait(ms: u32) {
    gloo_timers::future::TimeoutFuture::new(ms).await
}
/// An address under which the player can read a file of a meeting.
pub fn media(path: &str) -> String {
    convert(path).ok().and_then(|v| v.as_string()).unwrap_or_default()
}

#[derive(Clone, PartialEq, Debug)]
pub enum Page {
    Home,
    Meetings,
    Meeting(String),
    Settings,
}
#[derive(Clone, Copy)]
pub struct Ctx {
    pub settings: RwSignal<wire::Settings>,
    pub locale: RwSignal<String>,
    pub lang: Memo<Lang>,
    pub page: RwSignal<Page>,
    pub live: RwSignal<wire::Live>,
    pub lines: RwSignal<Vec<wire::Line>>,
    /// The newest picture of the meeting.
    pub view: RwSignal<Option<String>>,
    pub models: RwSignal<Vec<wire::Model>>,
    pub browsers: RwSignal<Vec<wire::Browser>>,
    pub plans: RwSignal<Vec<wire::Plan>>,
    pub picture: RwSignal<Option<String>>,
    pub tasks: RwSignal<BTreeMap<String, f32>>,
    /// The last message and whether it is bad news.
    pub message: RwSignal<Option<(bool, String)>>,
    pub release: RwSignal<Option<wire::Release>>,
    pub version: RwSignal<String>,
    /// Counts up when the list of meetings has changed.
    pub changed: RwSignal<u32>,
}
pub fn ctx() -> Ctx {
    expect_context()
}
impl Ctx {
    pub fn t(self, t: Tx) -> &'static str {
        t.get(self.lang.get())
    }
    pub fn fill(self, t: Tx, with: &str) -> String {
        self.t(t).replace("{}", with)
    }
    pub fn error(self, code: &str) -> String {
        text::error(code, self.lang.get())
    }
    pub fn go(self, page: Page) {
        self.page.set(page);
        if let Some(e) = document().get_element_by_id("main") {
            e.set_scroll_top(0);
        }
    }
    pub fn say(self, t: Tx) {
        self.show(false, t.get(self.lang.get_untracked()).into());
    }
    pub fn fail(self, code: &str) {
        if code != "cancelled" {
            self.show(true, text::error(code, self.lang.get_untracked()));
        }
    }
    fn show(self, bad: bool, text: String) {
        let m = Some((bad, text));
        self.message.set(m.clone());
        spawn(async move {
            wait(if bad { 9000 } else { 2400 }).await;
            if self.message.get_untracked() == m {
                self.message.set(None);
            }
        });
    }
    /// Reports an error and returns the value of a success.
    pub fn check<T>(self, r: Result<T, String>) -> Option<T> {
        r.map_err(|e| self.fail(&e)).ok()
    }
    pub fn change(self, f: impl FnOnce(&mut wire::Settings)) {
        self.settings.update(f);
        let settings = self.settings.get_untracked();
        spawn(async move {
            if let Some(s) = self.check(call::<wire::Settings>("save_settings", args! { settings: settings.clone() }).await)
                // The person may have gone on typing meanwhile.
                && self.settings.get_untracked() == settings
                && s != settings
            {
                self.settings.set(s);
            }
        });
    }
    pub fn busy(self) -> bool {
        self.live.get().phase != wire::Phase::Idle
    }
    pub fn progress(self, id: &str) -> Option<f32> {
        self.tasks.get().get(id).copied()
    }
    /// Runs a command whose progress shows under `id`.
    pub async fn track<T: DeserializeOwned>(self, id: &str, cmd: &str, args: impl Serialize) -> Option<T> {
        self.tasks.update(|t| {
            t.insert(id.into(), 0.);
        });
        let r = call::<T>(cmd, args).await;
        self.tasks.update(|t| {
            t.remove(id);
        });
        self.check(r)
    }
    pub fn cancel(self, id: String) {
        spawn(async move { drop(call::<()>("cancel", args! { id: id }).await) });
    }
    pub fn install(self, id: String) {
        spawn(async move {
            if let Some(list) = self.track::<Vec<wire::Model>>(&id, "install_model", args! { id: id.clone() }).await {
                self.models.set(list);
                if !self.ready() {
                    self.settings.update(|s| s.model = id.clone());
                }
            }
        });
    }
    /// The chosen speech model is on this computer.
    pub fn ready(self) -> bool {
        let id = self.settings.get().model;
        self.models.get().iter().any(|m| m.id == id && m.ready)
    }
    pub fn site(self, url: String) {
        spawn(async move { self.check(call::<()>("open_site", args! { url: url }).await); });
    }
    pub fn updates(self, asked: bool) {
        spawn(async move {
            match call::<Option<wire::Release>>("check_update", args! {}).await {
                Ok(Some(r)) => self.release.set(Some(r)),
                Ok(None) if asked => self.say(text::LATEST),
                Err(e) if asked => self.fail(&e),
                _ => {}
            }
        });
    }
}
pub const REPO: &str = "https://github.com/iN4sser/SpareSeat";

pub fn size(bytes: u64) -> String {
    if bytes >= 1_000_000_000 { format!("{:.1} GB", bytes as f64 / 1e9) } else { format!("{} MB", bytes / 1_000_000) }
}
pub fn clock(seconds: u32) -> String {
    let (h, m, s) = (seconds / 3600, seconds / 60 % 60, seconds % 60);
    if h > 0 { format!("{h}:{m:02}:{s:02}") } else { format!("{m:02}:{s:02}") }
}
/// A moment in the words of the chosen language. Digits stay Latin, as in the rest of the app.
pub fn moment(at: i64, lang: Lang) -> String {
    let d = js_sys::Date::new(&JsValue::from_f64(at as f64 * 1000.));
    let o = js_sys::Object::new();
    for (k, v) in [("dateStyle", "medium"), ("timeStyle", "short"), ("numberingSystem", "latn"), ("calendar", "gregory")] {
        let _ = js_sys::Reflect::set(&o, &k.into(), &v.into());
    }
    d.to_locale_string(lang.code(), &o).into()
}
