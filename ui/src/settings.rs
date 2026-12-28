//! Every setting. Each change is saved at once.
use crate::{api::*, args, parts::*};
use leptos::prelude::*;
use spareseat_shared::{text::*, *};

const NONE: Tx = Tx(["", "", "", "", "", ""]);
const PARTS: [(&str, Tx); 6] = [("guest", S_GUEST), ("join", S_JOIN), ("record", S_RECORD), ("text", S_TEXT), ("files", S_FILES), ("app", S_APP)];

#[component]
pub fn Pane() -> impl IntoView {
    let c = ctx();
    let part = RwSignal::new("guest");
    view! {
        <h1>{move || c.t(SETTINGS)}</h1>
        <div class="tabs" role="tablist">
            {PARTS.map(|(id, t)| view! { <button role="tab" class:on=move || part.get() == id aria-selected=move || (part.get() == id).to_string() on:click=move |_| part.set(id)>{move || c.t(t)}</button> }).collect_view()}
        </div>
        <div class="settings" role="tabpanel">
            {move || match part.get() {
                "guest" => view! { <Guest/> }.into_any(),
                "join" => view! { <Join/> }.into_any(),
                "record" => view! { <Record/> }.into_any(),
                "text" => view! { <Words/> }.into_any(),
                "files" => view! { <Files/> }.into_any(),
                _ => view! { <About/> }.into_any(),
            }}
        </div>
    }
}
fn say(c: Ctx, t: Tx) -> Signal<String> {
    Signal::derive(move || c.t(t).to_owned())
}

#[component]
fn Guest() -> impl IntoView {
    let c = ctx();
    let s = c.settings;
    let seen = move || {
        let n = s.get().name;
        c.fill(SEEN_AS, &format!("{} - {}", if n.is_empty() { "SpareSeat" } else { &n }, c.t(RECORDING_TAG)))
    };
    let choose = move |_| spawn(async move { if let Some(p) = c.check(call::<Option<String>>("pick_picture", args! {}).await) { c.picture.set(p) } });
    let remove = move |_| spawn(async move { if c.check(call::<()>("remove_picture", args! {}).await).is_some() { c.picture.set(None) } });
    let sign_in = move |p: Platform| spawn(async move { if c.check(call::<()>("sign_in", args! { platform: p }).await).is_some() { c.say(SIGN_IN_NOTE) } });
    view! {
        <div class="face-row">
            <div class="face">{move || match c.picture.get() { Some(p) => view! { <img src=p alt=""/> }.into_any(), None => view! { <Seat/> }.into_any() }}</div>
            <div class="words">
                <b>{move || c.t(PICTURE)}</b>
                <div class="buttons"><button on:click=choose>{move || c.t(PICTURE_CHOOSE)}</button>
                    <Show when=move || c.picture.get().is_some()><button on:click=remove>{move || c.t(REMOVE)}</button></Show></div>
            </div>
        </div>
        <label class="field"><span class="label">{move || c.t(NAME)}</span>
            <input type="text" maxlength="40" dir="auto" placeholder=move || c.t(NAME_HINT) prop:value=move || s.get().name on:change=move |e| c.change(|s| s.name = event_target_value(&e))/>
            <small dir="auto">{seen}</small>
        </label>
        <Toggle label=PICTURE_SHOW sub=PICTURE_SUB on=Signal::derive(move || s.get().picture) set=move |v| c.change(|s| s.picture = v)/>
        <Toggle label=ACCOUNT sub=ACCOUNT_SUB on=Signal::derive(move || s.get().signed_in) set=move |v| c.change(|s| s.signed_in = v)/>
        <Show when=move || s.get().signed_in>
            <div class="buttons inset">
                {[(Platform::Meet, "Google"), (Platform::Teams, "Microsoft"), (Platform::Zoom, "Zoom")].map(|(p, n)| view! { <button on:click=move |_| sign_in(p)>{move || c.fill(SIGN_IN, n)}</button> }).collect_view()}
                <button on:click=move |_| spawn(async move { if c.check(call::<()>("sign_out", args! {}).await).is_some() { c.say(SIGNED_OUT) } })>{move || c.t(SIGN_OUT)}</button>
            </div>
        </Show>
    }
}
#[component]
fn Join() -> impl IntoView {
    let c = ctx();
    let s = c.settings;
    let known = move || c.browsers.get().iter().any(|b| b.path == s.get().browser);
    let browser = move |e| {
        let v = event_target_value(&e);
        if v != "other" {
            return c.change(|s| s.browser = v);
        }
        spawn(async move {
            match c.check(call::<Option<String>>("pick_browser", args! {}).await).flatten() {
                Some(p) => c.change(|s| s.browser = p),
                // Shows the old choice again.
                None => s.update(|_| ()),
            }
        });
    };
    view! {
        <label class="field"><span class="label">{move || c.t(BROWSER)}</span>
            <select on:change=browser prop:value=move || s.get().browser>
                <option value="" selected=move || s.get().browser.is_empty()>{move || c.t(AUTO)}</option>
                {move || c.browsers.get().into_iter().map(|b| { let p = b.path.clone(); view! { <option value=b.path selected=move || s.get().browser == p>{b.name}</option> } }).collect_view()}
                {move || { let b = s.get().browser; (!b.is_empty() && !known()).then(|| view! { <option value=b.clone() selected>{b.clone()}</option> }) }}
                <option value="other">{move || c.t(OTHER_FILE)}</option>
            </select>
        </label>
        <Number label=LOBBY_WAIT unit=MINUTES min=1 max=120 value=Signal::derive(move || s.get().lobby_minutes) set=move |v| c.change(|s| s.lobby_minutes = v)/>
        <Number label=ALONE sub=ZERO_NEVER unit=MINUTES min=0 max=120 value=Signal::derive(move || s.get().alone_minutes) set=move |v| c.change(|s| s.alone_minutes = v)/>
        <Number label=QUIET sub=ZERO_NEVER unit=MINUTES min=0 max=240 value=Signal::derive(move || s.get().quiet_minutes) set=move |v| c.change(|s| s.quiet_minutes = v)/>
        <Number label=LONGEST unit=HOURS min=1 max=24 value=Signal::derive(move || s.get().max_hours) set=move |v| c.change(|s| s.max_hours = v)/>
        <Toggle label=INSIDE sub=INSIDE_SUB on=Signal::derive(move || s.get().inside) set=move |v| c.change(|s| s.inside = v)/>
        <Toggle label=HEAR sub=HEAR_SUB on=Signal::derive(move || s.get().hear) set=move |v| c.change(|s| s.hear = v)/>
    }
}
#[component]
fn Record() -> impl IntoView {
    let c = ctx();
    let s = c.settings;
    let keep = [("video", KEEP_VIDEO), ("sound", KEEP_SOUND_ONLY), ("text", KEEP_TEXT)];
    let video = move || s.get().keep == Keep::Video;
    view! {
        <Choice label=KEEP name="keep" options=keep.map(|(i, t)| (i.to_owned(), say(c, t))).to_vec()
            value=Signal::derive(move || match s.get().keep { Keep::Video => "video", Keep::Sound => "sound", Keep::Text => "text" }.to_owned())
            set=move |v| c.change(|s| s.keep = match v.as_str() { "sound" => Keep::Sound, "text" => Keep::Text, _ => Keep::Video })/>
        <Show when=video>
            <Choice label=QUALITY name="height" options=["720", "1080", "1440", "2160"].map(|h| (h.to_owned(), fixed(&if h == "2160" { "4K".into() } else { format!("{h}p") }))).to_vec()
                value=Signal::derive(move || s.get().height.to_string()) set=move |v| c.change(|s| s.height = v.parse().unwrap_or(1080))/>
            <Choice label=FPS name="fps" options=["10", "15", "24", "30"].map(|h| (h.to_owned(), fixed(h))).to_vec()
                value=Signal::derive(move || s.get().fps.to_string()) set=move |v| c.change(|s| s.fps = v.parse().unwrap_or(15))/>
            <Choice label=FORMAT name="format" options=["mp4", "webm"].map(|h| (h.to_owned(), fixed(if h == "mp4" { "MP4" } else { "WebM" }))).to_vec()
                value=Signal::derive(move || s.get().format) set=move |v| c.change(|s| s.format = v)/>
        </Show>
        <Toggle label=MICROPHONE on=Signal::derive(move || s.get().microphone) set=move |v| c.change(|s| s.microphone = v)/>
    }
}
#[component]
fn Words() -> impl IntoView {
    let c = ctx();
    let s = c.settings;
    let local = move || s.get().source == Source::Computer;
    let remove = move |id: String| spawn(async move { if let Some(l) = c.check(call::<Vec<Model>>("remove_model", args! { id: id }).await) { c.models.set(l) } });
    view! {
        <Toggle label=TRANSCRIBE on=Signal::derive(move || s.get().transcribe) set=move |v| c.change(|s| s.transcribe = v)/>
        <Choice label=SOURCE sub=SOURCE_SUB name="source" options=vec![("computer".into(), say(c, SOURCE_COMPUTER)), ("captions".into(), say(c, SOURCE_CAPTIONS))]
            value=Signal::derive(move || if local() { "computer" } else { "captions" }.to_owned())
            set=move |v| c.change(|s| s.source = if v == "captions" { Source::Captions } else { Source::Computer })/>
        <Toggle label=NAMES sub=NAMES_SUB on=Signal::derive(move || s.get().names) set=move |v| c.change(|s| s.names = v)/>
        <section class="field"><span class="label">{move || c.t(MODEL)}</span>
            <ul class="models">
                <For each=move || c.models.get() key=|m| (m.id.clone(), m.ready) let:m>
                    {
                        let (name, about) = text::model(&m.id);
                        let id = StoredValue::new(m.id.clone());
                        let used = Memo::new(move |_| s.get().model == id.get_value());
                        let loading = Memo::new(move |_| c.tasks.with(|t| t.contains_key(&id.get_value())));
                        view! {
                            <li class:on=move || used.get() && m.ready>
                                <span class="words"><span><b>{move || c.t(name)}</b>{m.advised.then(|| view! { <em>{move || c.t(ADVISED)}</em> })}</span><small>{move || c.t(about)}" · "{size(m.bytes)}</small></span>
                                <Show when=move || !loading.get() fallback=move || view! { <Progress id=id.get_value()/> }>
                                    {move || if !m.ready { view! { <button on:click=move |_| c.install(id.get_value())>{move || c.t(DOWNLOAD)}</button> }.into_any() }
                                        else if used.get() { view! { <span class="used"><Icon name="check"/>{move || c.t(IN_USE)}</span> }.into_any() }
                                        else { view! { <button on:click=move |_| c.change(|s| s.model = id.get_value())>{move || c.t(USE)}</button> }.into_any() }}
                                    <Show when=move || m.ready><button class="round" aria-label=move || c.t(REMOVE) title=move || c.t(REMOVE) disabled=move || c.busy() on:click=move |_| remove(id.get_value())><Icon name="trash"/></button></Show>
                                </Show>
                            </li>
                        }
                    }
                </For>
            </ul>
        </section>
        <label class="field"><span class="label">{move || c.t(SPOKEN)}</span>
            <select on:change=move |e| c.change(|s| s.spoken = event_target_value(&e))>
                <option value="auto" selected=move || s.get().spoken == "auto">{move || c.t(SPOKEN_AUTO)}</option>
                {SPOKEN_LIST.map(|(id, n)| view! { <option value=id selected=move || s.get().spoken == id>{n}</option> }).collect_view()}
            </select>
        </label>
        <Toggle label=TRANSLATE sub=TRANSLATE_SUB on=Signal::derive(move || s.get().translate) set=move |v| c.change(|s| s.translate = v)/>
        <label class="field"><span class="label">{move || c.t(HINTS)}</span>
            <input type="text" dir="auto" maxlength="400" prop:value=move || s.get().hints on:change=move |e| c.change(|s| s.hints = event_target_value(&e))/>
            <small>{move || c.t(HINTS_SUB)}</small>
        </label>
        <Number label=THREADS sub=ZERO_AUTO unit=NONE min=0 max=64 value=Signal::derive(move || s.get().threads) set=move |v| c.change(|s| s.threads = v)/>
    }
}
#[component]
fn Files() -> impl IntoView {
    let c = ctx();
    let s = c.settings;
    let folder = move |_| spawn(async move { if let Some(Some(p)) = c.check(call::<Option<String>>("pick_folder", args! {}).await) { c.change(|s| s.folder = p) } });
    view! {
        <div class="field"><span class="label">{move || c.t(SAVE_IN)}</span>
            <div class="path-row"><span class="path" dir="ltr">{move || s.get().folder}</span><button on:click=folder>{move || c.t(CHANGE)}</button>
                <button on:click=move |_| spawn(async move { c.check(call::<()>("open_folder", args! { id: "" }).await); })>{move || c.t(FOLDER)}</button></div>
        </div>
        <label class="field"><span class="label">{move || c.t(FILE_NAME)}</span>
            <input type="text" dir="ltr" maxlength="120" prop:value=move || s.get().file_name on:change=move |e| c.change(|s| s.file_name = event_target_value(&e))/>
            <small>{move || c.t(FILE_NAME_SUB)}</small>
        </label>
        <Toggle label=OWN_FOLDER on=Signal::derive(move || s.get().own_folder) set=move |v| c.change(|s| s.own_folder = v)/>
        <fieldset class="field"><legend>{move || c.t(EXPORTS_LABEL)}</legend>
            <div class="segments">
                {spareseat_shared::EXPORTS.map(|k| view! {
                    <label class="segment"><input type="checkbox" prop:checked=move || s.get().exports.iter().any(|e| e == k)
                        on:change=move |e| { let on = event_target_checked(&e); c.change(|s| { s.exports.retain(|e| e != k); if on { s.exports.push(k.into()) } }) }/><span>{k.to_uppercase()}</span></label>
                }).collect_view()}
            </div>
        </fieldset>
        <Toggle label=STAMPS on=Signal::derive(move || s.get().stamps) set=move |v| c.change(|s| s.stamps = v)/>
        <Toggle label=KEEP_WAV sub=KEEP_WAV_SUB on=Signal::derive(move || s.get().keep_sound) set=move |v| c.change(|s| s.keep_sound = v)/>
    }
}
#[component]
fn About() -> impl IntoView {
    let c = ctx();
    let s = c.settings;
    let asking = RwSignal::new(false);
    let reset = move |_| spawn(async move {
        if let Some(n) = c.check(call::<Settings>("reset_settings", args! {}).await) {
            s.set(n);
            asking.set(false);
        }
    });
    view! {
        <label class="field"><span class="label">{move || c.t(LANGUAGE)}</span>
            <select on:change=move |e| c.change(|s| s.lang = event_target_value(&e))>
                <option value="auto" selected=move || s.get().lang == "auto">{move || c.t(AS_SYSTEM)}</option>
                {Lang::ALL.map(|l| view! { <option value=l.code() selected=move || s.get().lang == l.code()>{l.name()}</option> }).collect_view()}
            </select>
        </label>
        <Choice label=THEME name="theme" options=[("dark", DARK), ("light", LIGHT), ("auto", AS_SYSTEM)].map(|(i, t)| (i.to_owned(), say(c, t))).to_vec()
            value=Signal::derive(move || s.get().theme) set=move |v| c.change(|s| s.theme = v)/>
        <Toggle label=NOTIFY on=Signal::derive(move || s.get().notify) set=move |v| c.change(|s| s.notify = v)/>
        <Toggle label=UPDATES on=Signal::derive(move || s.get().updates) set=move |v| c.change(|s| s.updates = v)/>
        <div class="buttons">
            <button on:click=move |_| c.updates(true)>{move || c.t(CHECK_NOW)}</button>
            <button on:click=move |_| { let l = c.lang.get_untracked().code(); c.site(format!("{REPO}/blob/main/docs/{l}.md")) }>{move || c.t(HELP)}</button>
            <button on:click=move |_| c.site(REPO.into())>{move || c.t(SOURCE_CODE)}</button>
            <button on:click=move |_| asking.set(true)>{move || c.t(RESET)}</button>
        </div>
        <Show when=move || asking.get()>
            <div class="ask" role="alertdialog"><p>{move || c.t(RESET_ASK)}</p>
                <button class="stop" on:click=reset>{move || c.t(RESET)}</button><button on:click=move |_| asking.set(false)>{move || c.t(CANCEL)}</button></div>
        </Show>
        <small>{move || c.t(VERSION)}" "{move || c.version.get()}</small>
    }
}
