//! All meetings, and one of them with its recording and its text.
use crate::{api::*, args, parts::*};
use leptos::prelude::*;
use spareseat_shared::{text::*, *};

#[component]
pub fn Item(m: Meeting, shown: String) -> impl IntoView {
    let c = ctx();
    let (id, at, seconds, platform) = (m.id.clone(), m.at, m.seconds, m.platform);
    let trouble = m.trouble.filter(|_| shown.is_empty());
    view! {
        <li>
            <button class="item" on:click=move |_| c.go(Page::Meeting(id.clone()))>
                <b dir="auto">{m.title}</b>
                <small>{move || format!("{} · {} · {}", moment(at, c.lang.get()), clock(seconds), platform_name(c, platform))}</small>
                {(!shown.is_empty()).then(|| view! { <span class="taste" dir="auto">{shown}</span> })}
                {trouble.map(|t| view! { <span class="taste">{move || c.error(&t)}</span> })}
            </button>
        </li>
    }
}

#[component]
pub fn Meetings() -> impl IntoView {
    let c = ctx();
    let query = RwSignal::new(String::new());
    let list = RwSignal::new(None::<Vec<(Meeting, String)>>);
    Effect::new(move |_| {
        c.changed.get();
        let q = query.get();
        spawn(async move {
            wait(if q.is_empty() { 0 } else { 180 }).await;
            if q == query.get_untracked() {
                list.set(c.check(call("meetings", args! { query: q }).await));
            }
        });
    });
    view! {
        <h1>{move || c.t(MEETINGS)}</h1>
        <label class="search"><Icon name="search"/><input type="search" aria-label=move || c.t(SEARCH) placeholder=move || c.t(SEARCH) prop:value=query on:input=move |e| query.set(event_target_value(&e))/></label>
        {move || list.get().map(|l| if l.is_empty() {
            let any = !query.get_untracked().trim().is_empty();
            view! {
                <div class="empty">
                    <Seat/>
                    <h2>{move || c.t(if any { NOTHING_FOUND } else { NONE_YET })}</h2>
                    {(!any).then(|| view! { <p>{move || c.t(NONE_YET_SUB)}</p> })}
                </div>
            }.into_any()
        } else {
            view! { <ul class="meetings">{l.into_iter().map(|(m, s)| view! { <Item m shown=s/> }).collect_view()}</ul> }.into_any()
        })}
    }
}

#[component]
pub fn Detail(id: String) -> impl IntoView {
    let c = ctx();
    let meeting = RwSignal::new(None::<Meeting>);
    let id = StoredValue::new(id);
    let query = RwSignal::new(String::new());
    let now = RwSignal::new(0f32);
    let editing = RwSignal::new(None::<usize>);
    let asking = RwSignal::new(false);
    // Linux web views cannot play files of the app, so the system's player steps in.
    let unplayable = RwSignal::new(false);
    let player = NodeRef::<leptos::html::Video>::new();
    spawn(async move {
        if let Some(m) = c.check(call::<Meeting>("meeting", args! { id: id.get_value() }).await) {
            let _ = meeting.try_set(Some(m));
        }
    });
    let lines = Memo::new(move |_| meeting.with(|m| m.as_ref().map(|m| m.lines.clone()).unwrap_or_default()));
    let file = Memo::new(move |_| meeting.with(|m| m.as_ref().and_then(|m| m.video.clone().or(m.sound.clone()))));
    let has_sound = Memo::new(move |_| meeting.with(|m| m.as_ref().is_some_and(|m| m.sound.is_some())));
    let seek = move |t: f32| {
        if let Some(v) = player.get_untracked() {
            v.set_current_time(t as f64);
            let _ = v.play();
        }
    };
    let title = move |e: web_sys::Event| {
        let t = event_target_value(&e);
        spawn(async move {
            if let Some(m) = c.check(call::<Meeting>("rename", args! { id: id.get_value(), title: t }).await) {
                meeting.set(Some(m));
                c.changed.update(|n| *n += 1);
            }
        });
    };
    let write = move |_| {
        spawn(async move {
            if let Some(m) = c.track::<Meeting>("write", "write_down", args! { id: id.get_value() }).await {
                let _ = meeting.try_set(Some(m));
                c.changed.update(|n| *n += 1);
            }
        });
    };
    let run = move |cmd: &'static str, more: Option<String>, then: Option<Tx>| {
        spawn(async move {
            if c.check(call::<()>(cmd, args! { id: id.get_value(), kind: more }).await).is_some()
                && let Some(t) = then
            {
                c.say(t);
            }
        })
    };
    let delete = move |_| {
        spawn(async move {
            if c.check(call::<()>("delete", args! { id: id.get_value() }).await).is_some() {
                c.changed.update(|n| *n += 1);
                c.say(DELETED);
                c.go(Page::Meetings);
            }
        })
    };
    view! {
        <button class="plain back" on:click=move |_| c.go(Page::Meetings)><Icon name="back"/>{move || c.t(MEETINGS)}</button>
        <Show when=move || meeting.with(|m| m.is_some())>
            <header class="head">
                <input class="title" type="text" dir="auto" aria-label=move || c.t(TITLE) prop:value=move || meeting.get().map(|m| m.title) on:change=title/>
                <small>{move || meeting.get().map(|m| format!("{} · {} · {}", moment(m.at, c.lang.get()), clock(m.seconds), platform_name(c, m.platform)))}</small>
            </header>
            {move || file.get().filter(|_| !unplayable.get()).map(|f| {
                let sound = !["mp4", "webm", "mov"].iter().any(|e| f.to_lowercase().ends_with(e));
                view! { <video class="player" class:sound=sound controls preload="metadata" node_ref=player src=media(&f) on:error=move |_| unplayable.set(true) on:timeupdate=move |_| { if let Some(v) = player.get_untracked() { now.set(v.current_time() as f32) } }></video> }
            })}
            {move || meeting.get().and_then(|m| m.trouble).map(|t| view! { <p class="note" role="status">{move || c.error(&t)}</p> })}
            <div class="buttons bar">
                <Show when=move || unplayable.get()><button on:click=move |_| run("play", None, None)><Icon name="play"/>{move || c.t(PLAY)}</button></Show>
                <Show when=move || !lines.with(|l| l.is_empty())>
                    <button on:click=move |_| run("copy", None, Some(COPIED))><Icon name="copy"/>{move || c.t(COPY)}</button>
                    <label class="menu"><Icon name="save"/>
                        <select aria-label=move || c.t(EXPORT) on:change=move |e| {
                            run("export_as", Some(event_target_value(&e)), Some(EXPORTED));
                            event_target::<web_sys::HtmlElement>(&e).first_again();
                        }>
                            <option value="" selected disabled>{move || c.t(EXPORT)}</option>
                            {EXPORTS.map(|k| view! { <option value=k>{k.to_uppercase()}</option> }).collect_view()}
                        </select>
                    </label>
                </Show>
                <button on:click=move |_| run("open_folder", None, None)><Icon name="folder"/>{move || c.t(FOLDER)}</button>
                <Show when=move || has_sound.get() && c.progress("write").is_none()>
                    <button class:primary=move || lines.with(|l| l.is_empty()) title=move || c.t(WRITE_AGAIN_SUB) on:click=write><Icon name="redo"/>{move || c.t(if lines.with(|l| l.is_empty()) { WRITE } else { WRITE_AGAIN })}</button>
                </Show>
                <button class="danger" on:click=move |_| asking.set(true)><Icon name="trash"/>{move || c.t(DELETE)}</button>
            </div>
            <Show when=move || asking.get()>
                <div class="ask" role="alertdialog"><p>{move || c.t(DELETE_ASK)}</p>
                    <button class="stop" on:click=delete>{move || c.t(DELETE)}</button><button on:click=move |_| asking.set(false)>{move || c.t(CANCEL)}</button></div>
            </Show>
            <Show when=move || c.progress("write").is_some()><Progress id="write".into()/></Show>
            <Show when=move || !lines.with(|l| l.is_empty()) fallback=move || view! { <Show when=move || meeting.with(|m| m.as_ref().is_some_and(|m| m.trouble.is_none()))><p class="soft">{move || c.t(NO_TEXT)}</p></Show> }>
                <label class="search"><Icon name="search"/><input type="search" aria-label=move || c.t(SEARCH) placeholder=move || c.t(SEARCH) prop:value=query on:input=move |e| query.set(event_target_value(&e))/></label>
                <div class="text">
                    <For each=move || { let q = query.get().trim().to_lowercase(); lines.get().into_iter().enumerate().filter(|l| q.is_empty() || l.1.text.to_lowercase().contains(&q) || l.1.who.to_lowercase().contains(&q)).collect::<Vec<_>>() }
                        key=|l| (l.0, l.1.text.clone(), l.1.who.clone()) let:l>
                        <LineRow index=l.0 line=l.1 now editing id seek done=move |m| meeting.set(Some(m))/>
                    </For>
                </div>
            </Show>
        </Show>
    }
}
trait First {
    fn first_again(&self);
}
impl First for web_sys::HtmlElement {
    /// Puts a menu back to its first entry, so the same one can be chosen again.
    fn first_again(&self) {
        let _ = js_sys::Reflect::set(self, &"selectedIndex".into(), &0.into());
    }
}

#[component]
fn LineRow(index: usize, line: Line, now: RwSignal<f32>, editing: RwSignal<Option<usize>>, id: StoredValue<String>, seek: impl Fn(f32) + Copy + 'static, done: impl Fn(Meeting) + Copy + Send + Sync + 'static) -> impl IntoView {
    let c = ctx();
    let (start, end) = (line.start, line.end);
    let on = Memo::new(move |_| (start..end.max(start + 0.5)).contains(&now.get()) && now.get() > 0.);
    let (who, text, all) = (RwSignal::new(line.who.clone()), RwSignal::new(line.text.clone()), RwSignal::new(true));
    let line = StoredValue::new(line);
    let save = move || {
        let a = args! { id: id.get_value(), index: index, who: who.get_untracked(), text: text.get_untracked(), everywhere: all.get_untracked() };
        spawn(async move {
            if let Some(m) = c.check(call::<Meeting>("edit", a).await) {
                editing.set(None);
                done(m);
            }
        });
    };
    view! {
        <div class="line" class:on=on>
            <button class="plain at" on:click=move |_| seek(start)>{clock(start as u32)}</button>
            <Show when=move || editing.get() == Some(index) fallback=move || view! {
                <p dir="auto">{line.with_value(|l| (!l.who.is_empty()).then(|| view! { <b>{l.who.clone()}</b>" " }))}{line.with_value(|l| l.text.clone())}</p>
                <button class="round pen" aria-label=move || c.t(EDIT) title=move || c.t(EDIT) on:click=move |_| editing.set(Some(index))><Icon name="pen"/></button>
            }>
                <form class="edit" on:submit=move |e| { e.prevent_default(); save() }>
                    <input type="text" dir="auto" aria-label=move || c.t(SPEAKER) placeholder=move || c.t(SPEAKER) prop:value=who on:input=move |e| who.set(event_target_value(&e))/>
                    <Show when=move || line.with_value(|l| !l.who.is_empty())>
                        <label class="inline"><input type="checkbox" prop:checked=all on:change=move |e| all.set(event_target_checked(&e))/>{move || c.t(EVERYWHERE)}</label>
                    </Show>
                    <textarea dir="auto" rows="3" aria-label=move || c.t(S_TEXT) prop:value=text on:input=move |e| text.set(event_target_value(&e))></textarea>
                    <div class="buttons"><button class="primary" type="submit">{move || c.t(SAVE)}</button><button type="button" on:click=move |_| editing.set(None)>{move || c.t(CANCEL)}</button></div>
                </form>
            </Show>
        </div>
    }
}
