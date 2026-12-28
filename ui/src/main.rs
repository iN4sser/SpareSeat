//! The interface. It runs in the app's window and asks the app for everything.
mod api;
mod home;
mod meetings;
mod parts;
mod settings;

use api::*;
use leptos::prelude::*;
use parts::Icon;
use spareseat_shared::{text::*, *};

fn main() {
    console_error_panic_hook::set_once();
    mount_to_body(Root);
}

#[component]
fn Root() -> impl IntoView {
    let settings = RwSignal::new(Settings::default());
    let locale = RwSignal::new(String::new());
    let c = Ctx {
        settings,
        locale,
        lang: Memo::new(move |_| Lang::choose(&settings.get().lang, &locale.get())),
        page: RwSignal::new(Page::Home),
        live: RwSignal::default(),
        lines: RwSignal::default(),
        view: RwSignal::default(),
        models: RwSignal::default(),
        browsers: RwSignal::default(),
        plans: RwSignal::default(),
        picture: RwSignal::default(),
        tasks: RwSignal::default(),
        message: RwSignal::default(),
        release: RwSignal::default(),
        version: RwSignal::default(),
        changed: RwSignal::default(),
    };
    provide_context(c);
    let loaded = RwSignal::new(false);
    let open = |p: Phase| !matches!(p, Phase::Idle | Phase::Writing);
    listen("live", move |l: Live| {
        if c.live.get_untracked().phase == Phase::Idle && l.phase != Phase::Idle {
            c.lines.set(vec![]);
            c.go(Page::Home);
        }
        if (l.window || !open(l.phase)) && c.view.with_untracked(|v| v.is_some()) {
            c.view.set(None);
        }
        c.live.set(l);
    });
    listen("line", move |l: Line| c.lines.update(|v| v.push(l)));
    listen("view", move |v: String| {
        if c.live.with_untracked(|l| open(l.phase) && !l.window) {
            c.view.set(Some(v));
        }
    });
    listen("plans", move |p: Vec<Plan>| c.plans.set(p));
    listen("dropped", move |()| {
        c.go(Page::Home);
        home::open_recording(c, true);
    });
    listen("failed", move |e: String| c.fail(&e));
    listen("done", move |id: String| {
        c.changed.update(|n| *n += 1);
        if c.page.get_untracked() == Page::Home {
            c.go(Page::Meeting(id));
        }
    });
    listen("task", move |u: Step| {
        c.tasks.update(|t| {
            if let Some(p) = t.get_mut(&u.id) {
                *p = u.progress;
            }
        })
    });
    spawn(async move {
        if let Some(s) = c.check(call::<Start>("begin", args! {}).await) {
            let look = s.settings.updates;
            c.locale.set(s.locale);
            c.settings.set(s.settings);
            c.version.set(s.version);
            c.models.set(s.models);
            c.browsers.set(s.browsers);
            c.plans.set(s.plans);
            c.lines.set(s.lines);
            c.live.set(s.live);
            c.picture.set(s.picture);
            loaded.set(true);
            if look {
                c.updates(false);
            }
        }
    });
    Effect::new(move |_| {
        let (l, theme) = (c.lang.get(), c.settings.get().theme);
        if let Some(e) = document().document_element() {
            let _ = e.set_attribute("lang", l.code());
            let _ = e.set_attribute("dir", if l == Lang::Ar { "rtl" } else { "ltr" });
            let _ = e.set_attribute("data-theme", &theme);
        }
    });
    // On the first start the speech model comes first. A meeting that is due does not wait for it.
    let first = Memo::new(move |_| {
        let s = c.settings.get();
        loaded.get() && !s.welcomed && !c.busy() && s.transcribe && s.source == Source::Computer && !c.models.with(|m| m.iter().any(|m| m.ready))
    });
    let nav = move |page: Page, icon: &'static str, label: Tx| {
        let p = page.clone();
        let on = move || match (&page, c.page.get()) {
            (Page::Meetings, Page::Meeting(_)) => true,
            (a, b) => *a == b,
        };
        view! {
            <button class="nav" class:on=on.clone() aria-current=move || on().then_some("page") on:click=move |_| c.go(p.clone())>
                <Icon name=icon/>
                <span>{move || c.t(label)}</span>
            </button>
        }
    };
    view! {
        <Show when=move || first.get()><home::Welcome/></Show>
        <Show when=move || loaded.get() && !first.get()>
            <div class="app">
                <nav class="side">
                    <div class="brand"><parts::Seat/><b>"SpareSeat"</b></div>
                    {nav(Page::Home, "home", HOME)}
                    {nav(Page::Meetings, "list", MEETINGS)}
                    {nav(Page::Settings, "gear", SETTINGS)}
                    <div class="grow"></div>
                    <Show when=move || c.release.get().is_some()><Newer/></Show>
                    <Show when=move || c.busy() && c.page.get() != Page::Home>
                        <button class="pill" on:click=move |_| c.go(Page::Home)>
                            <i class="light"></i>
                            <span>{move || clock(c.live.get().seconds)}</span>
                        </button>
                    </Show>
                </nav>
                <main id="main">
                    {move || match c.page.get() {
                        Page::Home => view! { <home::Home/> }.into_any(),
                        Page::Meetings => view! { <meetings::Meetings/> }.into_any(),
                        Page::Meeting(id) => view! { <meetings::Detail id/> }.into_any(),
                        Page::Settings => view! { <settings::Pane/> }.into_any(),
                    }}
                </main>
            </div>
        </Show>
        <div class="toast-place" role="status">
            {move || c.message.get().map(|(bad, text)| view! {
                <div class="toast" class:bad=bad>
                    <span>{text}</span>
                    <button class="round" aria-label=move || c.t(CLOSE) on:click=move |_| c.message.set(None)><Icon name="x"/></button>
                </div>
            })}
        </div>
    }
}

/// A new version, with its notes.
#[component]
fn Newer() -> impl IntoView {
    let c = ctx();
    let r = move || c.release.get();
    let act = move |_| {
        if r().is_some_and(|r| r.automatic) {
            spawn(async move { c.track::<()>("update", "install_update", args! {}).await; });
        } else {
            c.site(format!("{REPO}/releases/latest"));
        }
    };
    view! {
        <div class="newer">
            <b>{move || c.fill(NEW_VERSION, &r().map(|r| r.version).unwrap_or_default())}</b>
            <button class="primary" disabled=move || c.progress("update").is_some() || c.busy() on:click=act>
                {move || match c.progress("update") {
                    Some(p) => format!("{:.0}%", p * 100.),
                    None => c.t(if r().is_some_and(|r| r.automatic) { UPDATE_NOW } else { OPEN_PAGE }).into(),
                }}
            </button>
        </div>
    }
}
