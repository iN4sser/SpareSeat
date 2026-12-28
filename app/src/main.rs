#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
//! The desktop app: connects the interface to the engine.
mod share;
mod update;

use base64::Engine;
use spareseat_engine::{Result, Task, browser, export, library, link, models, picture, session, settings};
use spareseat_shared::*;
use std::{
    path::{Path, PathBuf},
    sync::{Mutex, MutexGuard, atomic::Ordering::Relaxed},
    time::{Duration, Instant, SystemTime},
};
use tauri::{AppHandle, DragDropEvent, Emitter, Manager, State, WindowEvent};
use tauri_plugin_clipboard_manager::ClipboardExt;
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_notification::NotificationExt;
use tauri_plugin_opener::OpenerExt;

#[derive(Default)]
pub struct App(Mutex<Inside>);
#[derive(Default)]
struct Inside {
    settings: Settings,
    plans: Vec<Plan>,
    session: Option<session::Handle>,
    live: Live,
    lines: Vec<Line>,
    /// Name and switch of the one long job that may run beside a meeting.
    tasks: Vec<(String, Task)>,
    /// The file that was last dropped on the window.
    dropped: Option<PathBuf>,
}
impl App {
    fn get(&self) -> MutexGuard<'_, Inside> {
        self.0.lock().unwrap()
    }
    pub fn occupied(&self) -> bool {
        let i = self.get();
        i.session.is_some() || !i.tasks.is_empty()
    }
}
fn lang(s: &Settings) -> Lang {
    Lang::choose(&s.lang, &sys_locale::get_locale().unwrap_or_default())
}
/// Runs slow work away from the interface.
async fn blocking<T: Send + 'static>(f: impl FnOnce() -> Result<T> + Send + 'static) -> Result<T> {
    tauri::async_runtime::spawn_blocking(f).await.map_err(|_| "unknown".to_owned())?
}
/// Runs a job that the interface can follow and cancel under this name.
async fn tracked<T: Send + 'static>(app: AppHandle, name: &str, f: impl FnOnce(&Task) -> Result<T> + Send + 'static) -> Result<T> {
    let (a, id, last) = (app.clone(), name.to_owned(), Mutex::new(Instant::now()));
    let task = Task::new(move |p| {
        let mut l = last.lock().unwrap();
        if p >= 1. || l.elapsed() > Duration::from_millis(90) {
            *l = Instant::now();
            let _ = a.emit("task", Step { id: id.clone(), progress: p });
        }
    });
    {
        let state = app.state::<App>();
        let mut i = state.get();
        if i.tasks.iter().any(|t| t.0 == name) {
            return Err("busy".into());
        }
        i.tasks.push((name.to_owned(), task.clone()));
    }
    let result = blocking(move || f(&task)).await;
    app.state::<App>().get().tasks.retain(|t| t.0 != name);
    result
}

#[tauri::command]
async fn begin(app: AppHandle) -> Result<Start> {
    let (settings, plans, live, lines) = {
        let state = app.state::<App>();
        let i = state.get();
        (i.settings.clone(), i.plans.clone(), i.live.clone(), i.lines.clone())
    };
    dress(&app, &settings.theme);
    let version = app.package_info().version.to_string();
    blocking(move || {
        Ok(Start {
            settings,
            version,
            system: std::env::consts::OS.into(),
            locale: sys_locale::get_locale().unwrap_or_default(),
            browsers: browser::find(),
            models: models::list(),
            plans,
            live,
            lines,
            picture: face(),
        })
    })
    .await
}
/// The profile picture for the interface.
fn face() -> Option<String> {
    let b = std::fs::read(picture::file()).ok()?;
    Some(format!("data:image/png;base64,{}", base64::engine::general_purpose::STANDARD.encode(b)))
}
/// Gives the system's title bar the same look as the page.
fn dress(app: &AppHandle, theme: &str) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.set_theme(match theme {
            "light" => Some(tauri::Theme::Light),
            "auto" => None,
            _ => Some(tauri::Theme::Dark),
        });
    }
}
#[tauri::command]
fn save_settings(app: AppHandle, state: State<App>, settings: Settings) -> Result<Settings> {
    let s = settings::tidy(settings);
    settings::save(&s)?;
    dress(&app, &s.theme);
    state.get().settings = s.clone();
    Ok(s)
}
#[tauri::command]
fn reset_settings(app: AppHandle, state: State<App>) -> Result<Settings> {
    // What the person made stays: their name, their model and the language they read.
    let old = state.get().settings.clone();
    save_settings(app, state, Settings { name: old.name, model: old.model, lang: old.lang, welcomed: old.welcomed, ..Default::default() })
}

fn note(app: &AppHandle, title: &str, body: &str) {
    if app.state::<App>().get().settings.notify {
        let _ = app.notification().builder().title(title).body(body).show();
    }
}
/// Starts a recording: of a meeting, or of the person's own screen.
fn launch(app: &AppHandle, invite: Option<link::Invite>, title: String) -> Result<()> {
    let state = app.state::<App>();
    let mut i = state.get();
    if i.session.is_some() {
        return Err("busy".into());
    }
    let s = i.settings.clone();
    let l = lang(&s);
    i.lines.clear();
    let a = app.clone();
    let on = move |e| {
        let state = a.state::<App>();
        match e {
            session::Event::Live(live) => {
                let old = std::mem::replace(&mut state.get().live, live.clone());
                if live.phase == Phase::Idle {
                    state.get().session = None;
                } else if old.phase != live.phase || old.note != live.note {
                    match live.phase {
                        Phase::Help if live.note != "choose-screen" => note(&a, text::P_HELP.get(l), &text::error(&live.note, l)),
                        Phase::Recording if old.phase != Phase::Paused && live.platform != Some(Platform::Screen) => note(&a, &live.title, text::N_JOINED.get(l)),
                        _ => {}
                    }
                }
                let _ = a.emit("live", live);
            }
            session::Event::Line(line) => {
                state.get().lines.push(line.clone());
                let _ = a.emit("line", line);
            }
            session::Event::View(jpeg) => {
                // Nobody looks at a window that is put away.
                if a.get_webview_window("main").is_some_and(|w| w.is_visible().unwrap_or(true) && !w.is_minimized().unwrap_or(false)) {
                    let _ = a.emit("view", format!("data:image/jpeg;base64,{}", base64::engine::general_purpose::STANDARD.encode(jpeg)));
                }
            }
            session::Event::Done(m) => {
                note(&a, &m.title, text::N_DONE.get(l));
                let _ = a.emit("done", m.id.clone());
            }
            session::Event::Failed(code) => {
                if code != "cancelled" {
                    note(&a, "SpareSeat", &text::error(&code, l));
                }
                let _ = a.emit("failed", code);
            }
        }
    };
    // The engine needs the runtime of the app around it.
    let runtime = tauri::async_runtime::handle();
    let _inside = runtime.inner().enter();
    let handle = session::start(s, session::Order { invite, title, lang: l }, std::sync::Arc::new(on))?;
    i.session = Some(handle);
    Ok(())
}
#[tauri::command(async)]
fn join(app: AppHandle, link: String, title: String) -> Result<()> {
    launch(&app, Some(link::read(&link)?), title)
}
#[tauri::command(async)]
fn record_screen(app: AppHandle, title: String) -> Result<()> {
    launch(&app, None, title)
}
#[tauri::command]
fn which(link: String) -> Option<Platform> {
    link::read(&link).ok().map(|i| i.platform)
}
#[tauri::command]
fn order(state: State<App>, what: String) {
    if let Some(s) = &state.get().session {
        s.send(match what.as_str() {
            "pause" => session::Cmd::Pause(true),
            "resume" => session::Cmd::Pause(false),
            "show" => session::Cmd::Show,
            _ => session::Cmd::Stop,
        });
    }
}
/// What the person does on the picture of the meeting.
#[tauri::command]
fn hand(state: State<App>, hand: Hand) {
    if let Some(s) = &state.get().session {
        s.send(session::Cmd::Hand(hand));
    }
}

fn now() -> i64 {
    SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64)
}
#[tauri::command]
fn add_plan(state: State<App>, link: String, title: String, at: i64) -> Result<Vec<Plan>> {
    let platform = link::read(&link)?.platform;
    if at < now() - 60 {
        return Err("past".into());
    }
    let mut i = state.get();
    let id = format!("{at}-{}", i.plans.iter().filter(|p| p.at == at).count());
    i.plans.push(Plan { id, link, title, platform, at });
    i.plans.sort_by_key(|p| p.at);
    settings::save_plans(&i.plans)?;
    Ok(i.plans.clone())
}
#[tauri::command]
fn remove_plan(state: State<App>, id: String) -> Result<Vec<Plan>> {
    let mut i = state.get();
    i.plans.retain(|p| p.id != id);
    settings::save_plans(&i.plans)?;
    Ok(i.plans.clone())
}
/// Takes the reserved seats when their time comes.
fn watch_plans(app: AppHandle) {
    std::thread::spawn(move || {
        loop {
            std::thread::sleep(Duration::from_secs(4));
            let state = app.state::<App>();
            let due = {
                let mut i = state.get();
                let time = now();
                // A meeting that began long ago, while the computer slept, is not joined any more.
                let count = i.plans.len();
                i.plans.retain(|p| p.at > time - 1800);
                let due = if i.session.is_none() { i.plans.iter().position(|p| p.at <= time) } else { None }.map(|n| i.plans.remove(n));
                if count != i.plans.len() {
                    let _ = settings::save_plans(&i.plans);
                    let _ = app.emit("plans", i.plans.clone());
                }
                due
            };
            if let Some(p) = due
                && let Err(e) = link::read(&p.link).and_then(|i| launch(&app, Some(i), p.title))
            {
                let l = lang(&state.get().settings);
                note(&app, "SpareSeat", &text::error(&e, l));
                let _ = app.emit("failed", e);
            }
        }
    });
}

/// All meetings without their lines, each with the first place where the searched words occur.
#[tauri::command]
async fn meetings(query: String) -> Result<Vec<(Meeting, String)>> {
    blocking(move || {
        let q = query.trim().to_lowercase();
        let found = library::list().into_iter().filter_map(|mut m| {
            let lines = std::mem::take(&mut m.lines);
            let hit = lines.iter().find(|l| q.is_empty() || l.text.to_lowercase().contains(&q) || l.who.to_lowercase().contains(&q));
            let shown = hit.map(|l| l.text.chars().take(160).collect::<String>()).unwrap_or_default();
            (hit.is_some() || q.is_empty() || m.title.to_lowercase().contains(&q)).then_some((m, shown))
        });
        Ok(found.collect())
    })
    .await
}
#[tauri::command]
async fn meeting(app: AppHandle, id: String) -> Result<Meeting> {
    let m = blocking(move || library::get(&id)).await?;
    // The player may read this meeting's files and nothing else.
    for f in m.video.iter().chain(&m.sound).filter(|f| Path::new(f).is_file()) {
        let _ = app.asset_protocol_scope().allow_file(f);
    }
    Ok(m)
}
#[tauri::command]
async fn rename(app: AppHandle, id: String, title: String) -> Result<Meeting> {
    let s = app.state::<App>().get().settings.clone();
    blocking(move || library::rename(&id, &title, &s)).await
}
/// Hands the recording, the text or both to another app. False when the folder opened instead.
#[tauri::command]
async fn share(window: tauri::WebviewWindow, id: String, what: String, spot: share::Spot) -> Result<bool> {
    let m = library::get(&id)?;
    let stamps = window.state::<App>().get().settings.stamps;
    blocking(move || {
        let mut files = vec![];
        if what != "text" {
            files.push(m.small.iter().chain(&m.video).chain(&m.sound).map(PathBuf::from).find(|f| f.is_file()).ok_or("missing-file")?);
        }
        if what != "recording" {
            files.push(export::write(&m, "txt", stamps)?);
        }
        if share::share(&window, m.title, files.clone(), spot)? {
            return Ok(true);
        }
        window.opener().reveal_items_in_dir(files).map_err(|_| "unknown")?;
        Ok(false)
    })
    .await
}
#[tauri::command]
fn edit(state: State<App>, id: String, index: usize, who: String, text: String, everywhere: bool) -> Result<Meeting> {
    library::edit(&id, index, &who, &text, everywhere, &state.get().settings)
}
#[tauri::command]
async fn delete(id: String) -> Result<()> {
    blocking(move || library::delete(&id)).await
}
#[tauri::command]
async fn write_down(app: AppHandle, id: String) -> Result<Meeting> {
    let s = app.state::<App>().get().settings.clone();
    tracked(app, "write", move |t| library::write_down(&id, &s, t)).await
}
#[tauri::command]
async fn compress(app: AppHandle, id: String, least: bool) -> Result<Meeting> {
    // Both need the whole computer, and the recording cannot wait.
    let s = {
        let state = app.state::<App>();
        let i = state.get();
        if i.session.is_some() {
            return Err("busy".into());
        }
        i.settings.clone()
    };
    tracked(app, "compress", move |t| tauri::async_runtime::block_on(library::compress(&id, least, &s, t))).await
}
#[tauri::command]
async fn replace(id: String) -> Result<Meeting> {
    blocking(move || library::replace(&id)).await
}
#[tauri::command]
async fn import(app: AppHandle, dropped: bool) -> Result<Option<Meeting>> {
    let kinds = ["mp4", "m4a", "mp3", "wav", "flac", "mov", "ogg", "mkv", "vtt", "srt"];
    let file = if dropped { app.state::<App>().get().dropped.take() } else { pick(&app, "Meeting", &kinds).await? };
    let Some(file) = file else { return Ok(None) };
    let s = app.state::<App>().get().settings.clone();
    tracked(app, "import", move |t| library::import(&file, &s, t)).await.map(Some)
}
#[tauri::command]
fn export_as(state: State<App>, id: String, kind: String) -> Result<()> {
    let m = library::get(&id)?;
    export::write(&m, &kind, state.get().settings.stamps).map(drop)
}
#[tauri::command]
fn copy(app: AppHandle, state: State<App>, id: String) -> Result<()> {
    let text = export::text(&library::get(&id)?, "txt", state.get().settings.stamps)?;
    app.clipboard().write_text(text).map_err(|_| "unknown".into())
}
/// Plays the recording in the system's own player.
#[tauri::command]
fn play(app: AppHandle, id: String) -> Result<()> {
    let m = library::get(&id)?;
    let file = m.video.or(m.sound).filter(|f| Path::new(f).is_file()).ok_or("missing-file")?;
    app.opener().open_path(file, None::<&str>).map_err(|_| "unknown".into())
}
#[tauri::command]
fn open_folder(app: AppHandle, state: State<App>, id: String) -> Result<()> {
    let folder = if id.is_empty() { state.get().settings.folder.clone() } else { library::get(&id)?.folder };
    if id.is_empty() {
        std::fs::create_dir_all(&folder).map_err(|_| "folder")?;
    }
    if !Path::new(&folder).is_dir() {
        return Err("missing-file".into());
    }
    app.opener().open_path(folder, None::<&str>).map_err(|_| "unknown".into())
}

/// Opens the system's file dialog. In a debug build SPARESEAT_PICK stands in for it.
async fn pick(app: &AppHandle, name: &str, kinds: &[&str]) -> Result<Option<PathBuf>> {
    if cfg!(debug_assertions) && let Some(p) = std::env::var_os("SPARESEAT_PICK") {
        return Ok(Some(p.into()));
    }
    let mut d = app.dialog().file();
    if !kinds.is_empty() {
        d = d.add_filter(name, kinds);
    }
    let file = blocking(move || Ok(d.blocking_pick_file())).await?;
    Ok(file.and_then(|f| f.into_path().ok()))
}
#[tauri::command]
async fn pick_folder(app: AppHandle) -> Result<Option<String>> {
    let d = app.dialog().file();
    let folder = blocking(move || Ok(d.blocking_pick_folder())).await?;
    Ok(folder.and_then(|f| f.into_path().ok()).map(|p| p.to_string_lossy().into_owned()))
}
#[tauri::command]
async fn pick_browser(app: AppHandle) -> Result<Option<String>> {
    let kinds: &[&str] = if cfg!(windows) { &["exe"] } else { &[] };
    let Some(mut p) = pick(&app, "Browser", kinds).await? else { return Ok(None) };
    // On a Mac the program sits inside the app.
    if p.extension().is_some_and(|e| e == "app") {
        let name = p.file_stem().unwrap_or_default().to_owned();
        p = p.join("Contents/MacOS").join(name);
    }
    if p.is_file() { Ok(Some(p.to_string_lossy().into_owned())) } else { Err("browser".into()) }
}
#[tauri::command]
async fn pick_picture(app: AppHandle) -> Result<Option<String>> {
    if let Some(p) = pick(&app, "Picture", &["png", "jpg", "jpeg", "webp", "bmp"]).await? {
        blocking(move || picture::set(&p)).await?;
    }
    Ok(face())
}
#[tauri::command]
fn remove_picture() -> Result<()> {
    picture::remove()
}
#[tauri::command]
async fn install_model(app: AppHandle, id: String) -> Result<Vec<Model>> {
    let name = id.clone();
    tracked(app.clone(), &name, move |t| models::download(&id, t)).await?;
    // The first model is used without asking.
    let state = app.state::<App>();
    let mut i = state.get();
    if models::ready(&i.settings.model).is_none() {
        i.settings.model = name;
        settings::save(&i.settings)?;
    }
    Ok(models::list())
}
#[tauri::command]
fn remove_model(id: String) -> Result<Vec<Model>> {
    models::remove(&id)?;
    Ok(models::list())
}
#[tauri::command]
fn cancel(state: State<App>, id: String) {
    if let Some(t) = state.get().tasks.iter().find(|t| t.0 == id) {
        t.1.cancel.store(true, Relaxed);
    }
}
#[tauri::command]
fn sign_in(state: State<App>, platform: Platform) -> Result<()> {
    if state.get().session.is_some() {
        return Err("busy".into());
    }
    let page = match platform {
        Platform::Meet => "https://accounts.google.com/",
        Platform::Teams => "https://teams.microsoft.com/",
        _ => "https://zoom.us/signin",
    };
    let wanted = state.get().settings.browser.clone();
    browser::sign_in(&wanted, page)
}
#[tauri::command]
fn sign_out(state: State<App>) -> Result<()> {
    if state.get().session.is_some() { Err("busy".into()) } else { browser::sign_out() }
}
/// The interface can only open pages from this list.
#[tauri::command]
fn open_site(app: AppHandle, url: String) -> Result<()> {
    if !url.starts_with(env!("CARGO_PKG_REPOSITORY")) && url != "https://www.google.com/chrome/" {
        return Err("unknown".into());
    }
    app.opener().open_url(url, None::<&str>).map_err(|_| "unknown".into())
}

fn main() {
    let inside = Inside { settings: settings::load(), plans: settings::plans(), ..Default::default() };
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            if let Some(w) = app.get_webview_window("main") {
                let _ = w.unminimize();
                let _ = w.set_focus();
            }
        }))
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .manage(App(Mutex::new(inside)))
        .manage(update::Pending::default())
        .invoke_handler(tauri::generate_handler![
            begin, save_settings, reset_settings, join, record_screen, which, order, add_plan, remove_plan, meetings, meeting, rename,
            hand, share, edit, delete, write_down, compress, replace, import, export_as, copy, play, open_folder, pick_folder, pick_browser, pick_picture, remove_picture,
            install_model, remove_model, cancel, sign_in, sign_out, open_site, update::check_update, update::install_update
        ])
        .setup(|app| {
            watch_plans(app.handle().clone());
            Ok(())
        })
        .on_window_event(|w, e| match e {
            // Closing the window must not cut a recording short.
            WindowEvent::CloseRequested { api, .. } if w.state::<App>().occupied() => {
                api.prevent_close();
                let _ = w.minimize();
            }
            WindowEvent::DragDrop(DragDropEvent::Drop { paths, .. }) => {
                w.state::<App>().get().dropped = paths.first().cloned();
                let _ = w.emit("dropped", ());
            }
            _ => {}
        })
        .run(tauri::generate_context!())
        .expect("the window could not be opened");
}
