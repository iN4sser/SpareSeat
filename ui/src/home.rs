//! The first page: where to send the guest, and what it is doing now.
use crate::{api::*, args, parts::*};
use leptos::prelude::*;
use spareseat_shared::{text::*, *};
use wasm_bindgen::JsValue;

/// Opens a recording or a transcript, from the file dialog or dropped on the window.
pub fn open_recording(c: Ctx, dropped: bool) {
    spawn(async move {
        if let Some(Some(m)) = c.track::<Option<Meeting>>("import", "import", args! { dropped: dropped }).await {
            c.changed.update(|n| *n += 1);
            c.go(Page::Meeting(m.id));
        }
    });
}

#[component]
pub fn Home() -> impl IntoView {
    let c = ctx();
    let busy = Memo::new(move |_| c.busy());
    view! {
        {move || if busy.get() { view! { <Now/> }.into_any() } else { view! { <Send/> }.into_any() }}
    }
}

/// The row of seats. One is ours.
#[component]
fn Row() -> impl IntoView {
    view! { <div class="seats" aria-hidden="true"><Seat/><Seat/><div class="ours"><Seat/></div><Seat/><Seat/></div> }
}

#[component]
fn Send() -> impl IntoView {
    let c = ctx();
    let (link, title, at) = (RwSignal::new(String::new()), RwSignal::new(String::new()), RwSignal::new(String::new()));
    let later = RwSignal::new(false);
    let found = RwSignal::new(None::<Platform>);
    let waiting = RwSignal::new(false);
    let typed = move |v: String| {
        link.set(v.clone());
        spawn(async move {
            let p = call::<Option<Platform>>("which", args! { link: v.clone() }).await.ok().flatten();
            if link.get_untracked() == v {
                found.set(p);
            }
        });
    };
    let send = move || {
        let (l, t) = (link.get_untracked(), title.get_untracked());
        spawn(async move {
            if later.get_untracked() {
                let when = js_sys::Date::new(&JsValue::from_str(&at.get_untracked())).get_time() / 1000.;
                let when = if when.is_nan() { 0 } else { when as i64 };
                if let Some(p) = c.check(call::<Vec<Plan>>("add_plan", args! { link: l, title: t, at: when }).await) {
                    c.plans.set(p);
                    later.set(false);
                    [link, title, at].iter().for_each(|s| s.set(String::new()));
                    found.set(None);
                }
                return;
            }
            waiting.set(true);
            c.check(call::<()>("join", args! { link: l, title: t }).await);
            waiting.set(false);
        });
    };
    let screen = move |_| {
        let t = title.get_untracked();
        spawn(async move { c.check(call::<()>("record_screen", args! { title: t }).await); });
    };
    let import = move |_| open_recording(c, false);
    let recent = LocalResource::new(move || {
        c.changed.get();
        async move { call::<Vec<(Meeting, String)>>("meetings", args! { query: "" }).await.unwrap_or_default() }
    });
    view! {
        <section class="hero">
            <Row/>
            <h1>{move || c.t(HERO)}</h1>
            <p>{move || c.t(HERO_SUB)}</p>
            <form on:submit=move |e| { e.prevent_default(); send() }>
                <div class="link">
                    <input type="text" aria-label=move || c.t(LINK) placeholder=move || c.t(LINK_HINT) autocomplete="off" spellcheck="false"
                        prop:value=link on:input=move |e| typed(event_target_value(&e))/>
                    <button class="primary" type="submit" disabled=move || link.get().trim().is_empty() || waiting.get()>
                        {move || c.t(if later.get() { PLAN } else { JOIN })}
                    </button>
                </div>
                <Show when=move || found.get().is_some()>
                    <div class="more">
                        <b class="found"><Icon name="check"/>{move || found.get().map(|p| p.name())}</b>
                        <input type="text" aria-label=move || c.t(TITLE) placeholder=move || c.t(TITLE_HINT) prop:value=title on:input=move |e| title.set(event_target_value(&e))/>
                        <label class="inline"><input type="checkbox" role="switch" prop:checked=later on:change=move |e| later.set(event_target_checked(&e))/>{move || c.t(LATER)}</label>
                        <Show when=move || later.get()>
                            <input type="datetime-local" aria-label=move || c.t(WHEN) prop:value=at on:input=move |e| at.set(event_target_value(&e))/>
                            <small>{move || c.t(PLAN_NOTE)}</small>
                        </Show>
                    </div>
                </Show>
            </form>
            <small class="tell">{move || c.t(TELL_THEM)}</small>
        </section>
        <Ready/>
        <section class="ways">
            <button class="way" on:click=screen><Icon name="screen"/><span><b>{move || c.t(SCREEN)}</b><small>{move || c.t(SCREEN_SUB)}</small></span></button>
            <button class="way" on:click=import disabled=move || c.progress("import").is_some()><Icon name="file"/><span><b>{move || c.t(IMPORT)}</b><small>{move || c.t(IMPORT_SUB)}</small></span></button>
        </section>
        <Show when=move || c.progress("import").is_some()><section><Progress id="import".into()/></section></Show>
        <Show when=move || !c.plans.get().is_empty()>
            <section>
                <h2>{move || c.t(COMING)}</h2>
                <ul class="plans">
                    <For each=move || c.plans.get() key=|p| p.id.clone() let:p>
                        <li>
                            <Icon name="clock"/>
                            <span class="words"><b dir="auto">{if p.title.is_empty() { p.platform.name().to_owned() } else { p.title.clone() }}</b>
                                <small>{move || moment(p.at, c.lang.get())}" · "{p.platform.name()}</small></span>
                            <button class="round" aria-label=move || c.t(REMOVE) title=move || c.t(REMOVE) on:click={
                                let id = p.id.clone();
                                move |_| { let id = id.clone(); spawn(async move { if let Some(p) = c.check(call::<Vec<Plan>>("remove_plan", args! { id: id }).await) { c.plans.set(p) } }) }
                            }><Icon name="x"/></button>
                        </li>
                    </For>
                </ul>
            </section>
        </Show>
        {move || recent.get().filter(|l| !l.is_empty()).map(|l| view! {
            <section>
                <div class="between"><h2>{move || c.t(RECENT)}</h2><button class="plain" on:click=move |_| c.go(Page::Meetings)>{move || c.t(SEE_ALL)}</button></div>
                <ul class="meetings">{l.into_iter().take(4).map(|(m, s)| view! { <crate::meetings::Item m shown=s/> }).collect_view()}</ul>
            </section>
        })}
    }
}

/// The first start: which model turns speech into text.
#[component]
pub fn Welcome() -> impl IntoView {
    let c = ctx();
    let chosen = RwSignal::new(c.models.get_untracked().into_iter().find(|m| m.advised).map(|m| m.id).unwrap_or_default());
    let loading = Memo::new(move |_| c.tasks.with(|t| t.contains_key(&chosen.get())));
    let leave = move || c.change(|s| s.welcomed = true);
    view! {
        <main class="welcome">
            <div class="ours"><Seat/></div>
            <h1>{move || c.t(WELCOME)}</h1>
            <p>{move || c.t(WELCOME_SUB)}</p>
            <ul class="models" role="radiogroup" aria-label=move || c.t(MODEL)>
                {move || c.models.get().into_iter().map(|m| {
                    let (name, about) = text::model(&m.id);
                    let id = StoredValue::new(m.id);
                    let on = move || chosen.get() == id.get_value();
                    view! {
                        <li class:on=on><label>
                            <input type="radio" name="model" prop:checked=on disabled=move || loading.get() on:change=move |_| chosen.set(id.get_value())/>
                            <span class="words"><span><b>{move || c.t(name)}</b>{m.advised.then(|| view! { <em>{move || c.t(ADVISED)}</em> })}</span><small>{move || c.t(about)}</small></span>
                            <span class="num" dir="ltr">{size(m.bytes)}</span>
                        </label></li>
                    }
                }).collect_view()}
            </ul>
            <Show when=move || loading.get()><Progress id=chosen.get_untracked()/></Show>
            <div class="buttons">
                <Show when=move || !loading.get()><button class="primary" on:click=move |_| c.install(chosen.get_untracked())>{move || c.t(DOWNLOAD)}</button></Show>
                <button on:click=move |_| leave()>{move || c.t(if loading.get() { GO_ON } else { NOT_NOW })}</button>
            </div>
        </main>
    }
}

/// What is still missing before the first meeting.
#[component]
fn Ready() -> impl IntoView {
    let c = ctx();
    let name = RwSignal::new(c.settings.get_untracked().name);
    let no_name = Memo::new(move |_| c.settings.get().name.is_empty());
    let no_model = Memo::new(move |_| c.settings.get().transcribe && c.settings.get().source == Source::Computer && !c.ready());
    let no_browser = Memo::new(move |_| c.browsers.get().is_empty() && c.settings.get().browser.is_empty());
    // The one on its way, or the one that suits this computer.
    let best = move || {
        let list = c.models.get();
        let coming = list.iter().find(|m| c.tasks.with(|t| t.contains_key(&m.id)));
        coming.or(list.iter().find(|m| m.advised)).cloned()
    };
    view! {
        <Show when=move || no_name.get() || no_model.get() || no_browser.get()>
            <section class="ready">
                <h2>{move || c.t(READY_TITLE)}</h2>
                <ol>
                    <Show when=move || no_browser.get()>
                        <li>
                            <span class="words"><b>{move || c.t(STEP_BROWSER)}</b><small>{move || c.t(STEP_BROWSER_SUB)}</small></span>
                            <button on:click=move |_| c.site("https://www.google.com/chrome/".into())>{move || c.t(GET_CHROME)}</button>
                        </li>
                    </Show>
                    <Show when=move || no_name.get()>
                        <li>
                            <span class="words"><b>{move || c.t(STEP_NAME)}</b><small>{move || c.t(STEP_NAME_SUB)}</small></span>
                            <form class="inline" on:submit=move |e| { e.prevent_default(); let n = name.get_untracked(); if !n.trim().is_empty() { c.change(|s| s.name = n.trim().into()) } }>
                                <input type="text" maxlength="40" dir="auto" aria-label=move || c.t(NAME) placeholder=move || c.t(NAME_HINT) prop:value=name on:input=move |e| name.set(event_target_value(&e))/>
                                <button type="submit">{move || c.t(SAVE)}</button>
                            </form>
                        </li>
                    </Show>
                    <Show when=move || no_model.get()>
                        <li>
                            <span class="words"><b>{move || c.t(STEP_MODEL)}</b><small>{move || c.t(STEP_MODEL_SUB)}</small></span>
                            {move || best().map(|m| {
                                let id = m.id.clone();
                                if c.tasks.with(|t| t.contains_key(&id)) { view! { <Progress id/> }.into_any() }
                                else { view! { <button on:click=move |_| c.install(id.clone())>{move || c.t(DOWNLOAD)}" · "{size(m.bytes)}</button> }.into_any() }
                            })}
                        </li>
                    </Show>
                </ol>
            </section>
        </Show>
    }
}

/// The meeting that is going on.
#[component]
fn Now() -> impl IntoView {
    let c = ctx();
    let phase = Memo::new(move |_| c.live.get().phase);
    let order = move |what: &'static str| spawn(async move { drop(call::<()>("order", args! { what: what }).await) });
    let started = move || matches!(phase.get(), Phase::Recording | Phase::Paused);
    let words = move || match phase.get() {
        Phase::Idle | Phase::Opening => P_OPENING,
        Phase::Asking => P_ASKING,
        Phase::Lobby => P_LOBBY,
        Phase::Help => P_HELP,
        Phase::Recording => P_RECORDING,
        Phase::Paused => P_PAUSED,
        Phase::Writing => P_WRITING,
    };
    let seen = Memo::new(move |_| c.view.with(|v| v.is_some()));
    let seen = move || seen.get();
    // New lines come at the bottom, so the page follows them.
    let end = NodeRef::<leptos::html::Div>::new();
    Effect::new(move |_| {
        c.lines.track();
        if let Some(e) = end.get() {
            request_animation_frame(move || e.set_scroll_top(e.scroll_height()));
        }
    });
    view! {
        <section class="hero now" class:recording=move || phase.get() == Phase::Recording class:asking=move || matches!(phase.get(), Phase::Asking | Phase::Lobby | Phase::Opening)
            style:--level=move || format!("{:.2}", (c.live.get().level * 6.).min(1.))>
            <Show when=move || !seen()><Row/></Show>
            <h1>{move || c.t(words())}</h1>
            <Show when=move || started() || phase.get() == Phase::Writing><div class="time">{move || clock(c.live.get().seconds)}</div></Show>
            <p dir="auto">{move || c.live.get().title}</p>
            <Show when=move || !c.live.get().note.is_empty()><p class="note" role="alert">{move || c.error(&c.live.get().note)}</p></Show>
            <div class="facts">
                {move || c.live.get().people.map(|n| view! { <span><Icon name="people"/>{n}" "{move || c.t(PEOPLE)}</span> })}
                {move || (c.live.get().behind > 40 || phase.get() == Phase::Writing && c.live.get().behind > 0).then(|| view! { <span><Icon name="pen"/>{move || c.fill(BEHIND, &clock(c.live.get().behind))}</span> })}
            </div>
            <div class="buttons">
                <Show when=started>
                    <button on:click=move |_| order(if phase.get_untracked() == Phase::Paused { "resume" } else { "pause" })>
                        {move || if phase.get() == Phase::Paused { view! { <Icon name="play"/> } } else { view! { <Icon name="pause"/> } }}
                        {move || c.t(if phase.get() == Phase::Paused { RESUME } else { PAUSE })}
                    </button>
                </Show>
                <Show when=move || phase.get() != Phase::Writing && phase.get() != Phase::Opening && !(c.live.get().bare && started())>
                    <button on:click=move |_| order("show")><Icon name="window"/>{move || c.t(if !c.settings.with(|s| s.inside) || c.live.get().platform == Some(Platform::Screen) { SHOW_WINDOW } else if c.live.get().window { WINDOW_BACK } else { WINDOW_OUT })}</button>
                </Show>
                <button class="stop" on:click=move |_| order("stop")><Icon name="stop"/>
                    {move || c.t(if started() { STOP_LEAVE } else if phase.get() == Phase::Writing { STOP_WRITING } else { CANCEL })}
                </button>
            </div>
        </section>
        <Show when=seen>
            <View/>
        </Show>
        <Show when=move || started() || phase.get() == Phase::Writing>
            <div class="words-live" node_ref=end>
                <Show when=move || c.lines.with(|l| l.is_empty())>
                    <p class="soft">{move || { let s = c.settings.get(); c.t(if s.transcribe && (s.source == Source::Captions || c.ready()) { LIVE_EMPTY } else { LIVE_NO_TEXT }) }}</p>
                </Show>
                <For each=move || c.lines.get().into_iter().enumerate() key=|l| l.0 let:l>
                    <div class="line"><time>{clock(l.1.start as u32)}</time><p dir="auto">{(!l.1.who.is_empty()).then(|| view! { <b>{l.1.who.clone()}</b>" " })}{l.1.text.clone()}</p></div>
                </For>
            </div>
        </Show>
    }
}

/// The meeting itself. The mouse and the keyboard go through to it.
#[component]
fn View() -> impl IntoView {
    let c = ctx();
    let image = NodeRef::<leptos::html::Img>::new();
    let send = move |hand: Hand| spawn(async move { drop(call::<()>("hand", args! { hand: hand }).await) });
    let with = |alt: bool, ctrl: bool, meta: bool, shift: bool| alt as u32 | (ctrl as u32) << 1 | (meta as u32) << 2 | (shift as u32) << 3;
    let mouse = move |kind: &str, e: &web_sys::MouseEvent, by: f64| {
        let Some(i) = image.get_untracked() else { return };
        let r = i.get_bounding_client_rect();
        let (x, y) = ((e.client_x() as f64 - r.x()) / r.width(), (e.client_y() as f64 - r.y()) / r.height());
        let clicks = e.detail().max(1) as u32;
        send(Hand { kind: kind.into(), x, y, by, clicks, with: with(e.alt_key(), e.ctrl_key(), e.meta_key(), e.shift_key()), ..Default::default() });
    };
    let key = move |kind: &str, e: web_sys::KeyboardEvent| {
        // Escape gives the keyboard back to SpareSeat.
        if e.key() == "Escape" {
            if let Some(i) = image.get_untracked() {
                let _ = i.blur();
            }
        } else {
            e.prevent_default();
        }
        send(Hand { kind: kind.into(), key: e.key(), code: e.code(), number: e.key_code(), with: with(e.alt_key(), e.ctrl_key(), e.meta_key(), e.shift_key()), ..Default::default() });
    };
    let last = StoredValue::new(0f64);
    let help = move || c.live.get().phase == Phase::Help;
    view! {
        <div class="view" class:help=help>
            <img node_ref=image tabindex="0" draggable="false" alt=move || c.t(VIEW) src=move || c.view.get()
                on:mousedown=move |e| if e.button() == 0 { mouse("down", &e, 0.) }
                on:mouseup=move |e| if e.button() == 0 { mouse("up", &e, 0.) }
                on:mousemove=move |e| {
                    // Often enough for a menu to open, and no more.
                    if e.time_stamp() - last.get_value() > 80. {
                        last.set_value(e.time_stamp());
                        mouse("move", &e, 0.);
                    }
                }
                on:wheel=move |e| {
                    e.prevent_default();
                    mouse("wheel", &e, e.delta_y());
                }
                on:keydown=move |e| key("keydown", e)
                on:keyup=move |e| key("keyup", e)/>
            <Show when=help><p>{move || c.t(VIEW_HELP)}</p></Show>
        </div>
    }
}
