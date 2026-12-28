//! Small pieces that several pages use.
use crate::api::*;
use leptos::prelude::*;
use spareseat_shared::{Platform, Tx, text::*};

#[component]
pub fn Icon(name: &'static str) -> impl IntoView {
    let d = match name {
        "home" => "M4 11 12 4l8 7v8a1 1 0 0 1-1 1h-4v-6H9v6H5a1 1 0 0 1-1-1z",
        "list" => "M8 6h12M8 12h12M8 18h12M4 6h.01M4 12h.01M4 18h.01",
        "gear" => "M12 9a3 3 0 1 0 0 6 3 3 0 0 0 0-6zM19 12l2-1.5-2-3.5-2.400 1a7 7 0 0 0-1.700-1L14.500 4.500h-4L10 7a7 7 0 0 0-1.700 1L6 7l-2 3.500L6 12l-2 1.500L6 17l2.300-1a7 7 0 0 0 1.700 1l.500 2.500h4L15 17a7 7 0 0 0 1.700-1l2.300 1 2-3.500z",
        "x" => "M6 6l12 12M18 6 6 18",
        "back" => "M15 5l-7 7 7 7",
        "stop" => "M7 7h10v10H7z",
        "pause" => "M9 6v12M15 6v12",
        "play" => "M8 5.500v13l10-6.500z",
        "window" => "M4 5h16v14H4zM4 9h16",
        "screen" => "M3 5h18v11H3zM8 20h8M12 16v4",
        "file" => "M6 3h8l4 4v14H6zM14 3v4h4M9 13h6M9 17h6",
        "clock" => "M12 4a8 8 0 1 0 0 16 8 8 0 0 0 0-16zM12 8v4l3 2",
        "copy" => "M9 9h11v11H9zM5 15H4V4h11v1",
        "folder" => "M3 6h6l2 2h10v11H3z",
        "trash" => "M4 7h16M9 7V4h6v3M6 7l1 13h10l1-13",
        "pen" => "M4 20l1-4L16 5l3 3L8 19zM14 7l3 3",
        "redo" => "M20 12a8 8 0 1 1-2.500-5.800M20 3v4h-4",
        "share" => "M12 15V4M8 8l4-4 4 4M6 12v8h12v-8",
        "save" => "M12 4v11M7 11l5 5 5-5M5 20h14",
        "search" => "M11 4a7 7 0 1 0 0 14 7 7 0 0 0 0-14zM20 20l-4-4",
        "people" => "M9 11a3.500 3.500 0 1 0 0-7 3.500 3.500 0 0 0 0 7zM3 20c0-4 2.500-6 6-6s6 2 6 6M16 4.500a3.500 3.500 0 0 1 0 6M18 14.500c2 .800 3 2.700 3 5.500",
        "shrink" => "M4 9h5V4M9 9 4 4M20 15h-5v5M15 15l5 5",
        "check" => "M5 12.500l4.500 4.500L19 7",
        _ => "M12 7v6M12 17h.01",
    };
    let flip = name == "back";
    view! { <svg class="icon" class:flip=flip viewBox="0 0 24 24" aria-hidden="true"><path d=d/></svg> }
}
/// The mark of the app: a chair with a recording light.
#[component]
pub fn Seat() -> impl IntoView {
    view! {
        <svg class="seat" viewBox="280 190 464 660" aria-hidden="true">
            <g class="frame">
                <rect x="352" y="214" width="320" height="300" rx="92"/>
                <rect x="296" y="556" width="432" height="104" rx="52"/>
                <path d="M340 640h60l-26 170a28 28 0 0 1-56-8zM684 640h-60l26 170a28 28 0 0 0 56-8z"/>
            </g>
            <circle class="lamp" cx="512" cy="364" r="52"/>
        </svg>
    }
}
pub fn platform_name(c: Ctx, p: Platform) -> &'static str {
    match p {
        Platform::Screen => c.t(SCREEN),
        Platform::File => c.t(IMPORT),
        p => p.name(),
    }
}

/// A switch with its explanation.
#[component]
pub fn Toggle(label: Tx, #[prop(optional)] sub: Option<Tx>, #[prop(into)] on: Signal<bool>, set: impl Fn(bool) + 'static) -> impl IntoView {
    let c = ctx();
    view! {
        <label class="row">
            <span class="words"><span>{move || c.t(label)}</span>{sub.map(|s| view! { <small>{move || c.t(s)}</small> })}</span>
            <input type="checkbox" role="switch" prop:checked=on on:change=move |e| set(event_target_checked(&e))/>
        </label>
    }
}
#[component]
pub fn Number(label: Tx, #[prop(optional)] sub: Option<Tx>, unit: Tx, min: u32, max: u32, #[prop(into)] value: Signal<u32>, set: impl Fn(u32) + 'static) -> impl IntoView {
    let c = ctx();
    let bare = unit.0[0].is_empty();
    view! {
        <label class="row">
            <span class="words"><span>{move || c.t(label)}</span>{sub.map(|s| view! { <small>{move || c.t(s)}</small> })}</span>
            <span class="number">
                <input type="number" min=min max=max prop:value=move || value.get().to_string()
                    on:change=move |e| {
                        let n = event_target_value(&e).trim().parse::<u32>().unwrap_or(value.get_untracked()).clamp(min, max);
                        event_target::<web_sys::HtmlInputElement>(&e).set_value(&n.to_string());
                        set(n)
                    }/>
                {(!bare).then(|| view! { <span class="unit">{move || c.t(unit)}</span> })}
            </span>
        </label>
    }
}
/// One of a few choices, all in sight.
#[component]
pub fn Choice(label: Tx, #[prop(optional)] sub: Option<Tx>, name: &'static str, options: Vec<(String, Signal<String>)>, #[prop(into)] value: Signal<String>, set: impl Fn(String) + Copy + 'static) -> impl IntoView {
    let c = ctx();
    view! {
        <fieldset class="field">
            <legend>{move || c.t(label)}</legend>
            <div class="segments">
                {options.into_iter().map(|(id, text)| {
                    let (a, b) = (id.clone(), id.clone());
                    view! {
                        <label class="segment">
                            <input type="radio" name=name prop:checked=move || value.get() == a on:change=move |_| set(b.clone())/>
                            <span>{text}</span>
                        </label>
                    }
                }).collect_view()}
            </div>
            {sub.map(|s| view! { <small>{move || c.t(s)}</small> })}
        </fieldset>
    }
}
pub fn fixed(s: &str) -> Signal<String> {
    let s = s.to_owned();
    Signal::derive(move || s.clone())
}
/// Progress of a named job, with a way out.
#[component]
pub fn Progress(id: String) -> impl IntoView {
    let c = ctx();
    let (a, b) = (id.clone(), id);
    let part = move || c.progress(&a).unwrap_or(0.) * 100.;
    view! {
        <div class="progress">
            <progress max="100" prop:value=part.clone()></progress>
            <span class="num">{move || format!("{:.0}%", part())}</span>
            <button on:click=move |_| c.cancel(b.clone())>{move || c.t(CANCEL)}</button>
        </div>
    }
}
