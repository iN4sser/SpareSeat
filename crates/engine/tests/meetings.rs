//! Sends the guest to practice meetings in a real browser. Needs Chrome, Edge or Chromium.
//! SPARESEAT_TEST_BROWSER is the name or the path of the browser to use, and ONLY picks one of the meetings.
//! With SPARESEAT_TEST_MODEL=tiny that model is downloaded and the words are checked too.
use axum::{Router, extract::State, routing::{get, post}};
use spareseat_engine::{browser, library, link::Invite, models, picture, session::*, settings, sound};
use spareseat_shared::*;
use std::{path::Path, process::Command, sync::{Arc, Mutex}, time::{Duration, Instant}};

type Notes = Arc<Mutex<Vec<String>>>;
const PAGES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/pages/");
async fn practice() -> (String, Notes) {
    let notes = Notes::default();
    let page = |f: &'static str| get(move || async move { ([("content-type", "text/html")], std::fs::read(format!("{PAGES}{f}")).unwrap()) });
    let app = Router::new()
        .route("/meet", page("meet.html"))
        .route("/teams", page("teams.html"))
        .route("/zoom", page("zoom.html"))
        .route("/help", page("help.html"))
        .route("/common.js", get(|| async { ([("content-type", "text/javascript")], std::fs::read(format!("{PAGES}common.js")).unwrap()) }))
        .route("/speech.wav", get(|| async { ([("content-type", "audio/wav")], std::fs::read(format!("{PAGES}speech.wav")).unwrap()) }))
        .route("/note", post(|State(n): State<Notes>, b: String| async move { n.lock().unwrap().push(b) }))
        .with_state(notes.clone());
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    // Browsers treat localhost like a safe site, which camera and microphone need.
    let url = format!("http://localhost:{}", l.local_addr().unwrap().port());
    tokio::spawn(async move { axum::serve(l, app).await.unwrap() });
    (url, notes)
}
/// A smaller copy, a new name for both files, and the copy in the place of the original.
async fn shrinks(m: &Meeting, s: &Settings) {
    use spareseat_engine::Task;
    let stopped = Task::new(|_| {});
    stopped.cancel.store(true, std::sync::atomic::Ordering::Relaxed);
    assert_eq!(library::compress(&m.id, true, s, &stopped).await.unwrap_err(), "cancelled");
    for least in [false, true] {
        let (from, steps) = (Instant::now(), Arc::new(Mutex::new(vec![])));
        let seen = steps.clone();
        let c = library::compress(&m.id, least, s, &Task::new(move |p| seen.lock().unwrap().push(p))).await.unwrap();
        println!("  smaller ({least}): {:?} in {:?}, {} steps", c.sizes, from.elapsed(), steps.lock().unwrap().len());
        assert!(c.sizes[1] > 20_000 && c.sizes[1] < c.sizes[0] * 9 / 10, "{:?}", c.sizes);
        assert_eq!(c.video, m.video);
        // Nothing half done stays behind.
        assert_eq!(std::fs::read_dir(&m.folder).unwrap().flatten().filter(|f| ["mp4", "webm"].iter().any(|e| f.path().extension().is_some_and(|x| x == *e))).count(), 2);
        let wav = settings::data_dir().join("small.wav");
        // Opus, in every WebM and in what Chrome writes on Linux, cannot be read back here.
        let Ok(long) = sound::convert(Path::new(c.small.as_ref().unwrap()), &wav, &Task::new(|_| {})) else {
            assert!(cfg!(target_os = "linux") || c.small.unwrap().ends_with("webm"));
            continue;
        };
        assert!((long - m.seconds as f32).abs() < 2.5, "{long} for {}", m.seconds);
        let mut loud = 0;
        sound::read_wav(&wav, |b, _, _| {
            loud += b.iter().any(|x| x.unsigned_abs() > 2000) as u32;
            Ok(())
        })
        .unwrap();
        assert!(loud >= 8, "{loud} seconds with sound");
    }
    let named = library::rename(&m.id, &format!("{} again", m.title), s).unwrap();
    let small = named.small.clone().unwrap();
    assert!(Path::new(&small).is_file() && small.contains("again small.") && Path::new(named.video.as_ref().unwrap()).is_file(), "{named:?}");
    let r = library::replace(&m.id).unwrap();
    assert!(r.small.is_none() && r.video == named.video && !Path::new(&small).exists(), "{r:?}");
    assert_eq!(std::fs::metadata(r.video.as_ref().unwrap()).unwrap().len(), named.sizes[1]);
}
/// Nobody sees the browser, so a person helps on the picture of the page.
#[tokio::test(flavor = "multi_thread")]
#[ignore = "needs a browser"]
async fn takes_a_helping_hand() {
    let (url, notes) = practice().await;
    let out = settings::data_dir().join("out");
    std::fs::create_dir_all(&out).unwrap();
    let wanted = std::env::var("SPARESEAT_TEST_BROWSER").unwrap_or_default();
    let browser = browser::find().into_iter().find(|b| b.name == wanted).map_or(wanted, |b| b.path);
    let s = Settings { browser, folder: out.to_string_lossy().into(), ..settings::load() };
    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
    let order = Order { invite: Some(Invite { platform: Platform::Teams, url: format!("{url}/help"), passcode: String::new() }), title: String::new(), lang: Lang::En };
    let h = start(s, order, Arc::new(move |e| drop(tx.send(e)))).unwrap();
    let hand = |kind: &str, key: &str| h.send(Cmd::Hand(Hand { kind: kind.into(), key: key.into(), x: 0.5, y: 0.56, by: 100., clicks: 1, number: if key == "Enter" { 13 } else { 0 }, ..Default::default() }));
    let (mut help, mut window, mut pictures) = (false, false, 0);
    let end = tokio::time::timeout(Duration::from_secs(60), async {
        while let Some(e) = rx.recv().await {
            match e {
                Event::Live(l) if l.phase == Phase::Help && !help => {
                    assert!(l.note == "person" && !l.window, "{l:?}");
                    help = true;
                    ["move", "down", "up"].iter().for_each(|k| hand(k, ""));
                    for k in ["h", "i", " ", "س", "ل", "Enter"] {
                        hand("keydown", k);
                        hand("keyup", k);
                    }
                    hand("wheel", "");
                    let h = h.clone();
                    tokio::spawn(async move {
                        tokio::time::sleep(Duration::from_secs(4)).await;
                        h.send(Cmd::Show);
                    });
                }
                // The window opens when the person wants it. On a Mac the guest starts over for that.
                Event::Live(l) if help && l.window && !window => {
                    window = true;
                    h.send(Cmd::Stop);
                }
                Event::View(_) if help => pictures += 1,
                Event::Failed(e) => return e,
                _ => {}
            }
        }
        String::new()
    });
    assert_eq!(end.await.expect("too long"), "cancelled");
    let said = notes.lock().unwrap().clone();
    println!("  {said:?}, {pictures} pictures");
    assert!(window && pictures > 0 && ["focus", "typed hi سل", "wheel 1"].iter().all(|n| said.contains(&n.to_string())), "{said:?}");
}
async fn attend(s: &Settings, platform: Platform, url: String, passcode: &str) -> std::result::Result<(Meeting, Vec<Phase>, u32), String> {
    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
    let order = Order { invite: Some(Invite { platform, url, passcode: passcode.into() }), title: String::new(), lang: Lang::En };
    let _handle = start(s.clone(), order, Arc::new(move |e| drop(tx.send(e))))?;
    let (mut phases, mut people, mut views, mut seen, mut before) = (vec![], 0, vec![], false, false);
    let end = tokio::time::timeout(Duration::from_secs(120), async {
        while let Some(e) = rx.recv().await {
            match e {
                Event::Live(l) => {
                    people = people.max(l.people.unwrap_or(0));
                    seen |= l.window;
                    if phases.last() != Some(&l.phase) {
                        phases.push(l.phase);
                        println!("  {:?} {}", l.phase, l.note);
                    }
                }
                Event::Line(l) => println!("  [{:.1}-{:.1}] {}: {}", l.start, l.end, l.who, l.text),
                Event::View(jpeg) => {
                    before |= phases.last().is_some_and(|p| *p != Phase::Recording);
                    views.push(jpeg);
                }
                Event::Done(m) => return Ok(*m),
                Event::Failed(e) => return Err(e),
            }
        }
        Err("nothing".into())
    });
    let m = end.await.map_err(|_| "too long")??;
    // The live picture for the app's window keeps changing, although the browser is out of sight.
    let (all, bytes) = (views.len(), views.iter().map(Vec::len).max().unwrap_or(0));
    views.dedup();
    println!("  live picture: {all} times, {} different, up to {bytes} bytes", views.len());
    assert!(before && !seen, "shown before joining: {before}, a window was seen: {seen}");
    assert!(views.len() > 12 && views.iter().all(|v| v.starts_with(&[0xff, 0xd8])));
    std::fs::write(Path::new(&s.folder).join("view.jpg"), views.last().unwrap()).unwrap();
    Ok((m, phases, people))
}

/// The speech engine once came without the compiler's speed settings on Windows, and only in the released app.
#[test]
#[ignore = "downloads a model"]
fn writes_fast_and_stops_at_once() {
    use spareseat_engine::hear::{Piece, Way, Writer, mix};
    if models::ready("tiny").is_none() {
        models::download("tiny", &spareseat_engine::Task::new(|_| {})).unwrap();
    }
    let (model, mut data) = (models::ready("tiny").unwrap(), vec![]);
    sound::read_wav(&Path::new(PAGES).join("speech.wav"), |b, c, _| {
        data.extend(mix(b, c as usize));
        Ok(())
    })
    .unwrap();
    let write = |pieces: u64| {
        let mut w = Writer::start(&model, Way { live: true, ..Way::new(&Settings::default()) }, |a, b, t| println!("  [{a:.1}-{b:.1}] {t}"));
        w.add((0..pieces).map(|n| Piece { start: n * 30 * 16000, data: data.clone() }).collect());
        w.close();
        w
    };
    let time = Instant::now();
    assert_eq!(write(1).finish().unwrap(), "en");
    println!("one piece: {:.1} s", time.elapsed().as_secs_f32());
    // A Mac at GitHub has no graphics chip to speak of and prepares it for most of a minute.
    assert!(cfg!(target_os = "macos") || time.elapsed() < Duration::from_secs(12));
    let mut w = write(40);
    std::thread::sleep(Duration::from_millis(1500));
    let time = Instant::now();
    w.stop();
    while !w.done() {
        std::thread::sleep(Duration::from_millis(20));
    }
    assert_eq!(w.finish().unwrap_err(), "cancelled");
    println!("stopped after {:.1} s", time.elapsed().as_secs_f32());
    assert!(time.elapsed() < Duration::from_secs(3));
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "opens a browser"]
async fn joins_records_and_leaves() {
    let home = std::env::var_os("SPARESEAT_HOME").expect("set SPARESEAT_HOME to a folder for tests");
    let out = Path::new(&home).join("out");
    println!("browsers: {:?}", browser::find());
    let (url, notes) = practice().await;
    picture::set(&Path::new(PAGES).join("../../../../app/icons/icon.png")).unwrap();
    let model = std::env::var("SPARESEAT_TEST_MODEL").unwrap_or_default();
    if !model.is_empty() && models::ready(&model).is_none() {
        models::download(&model, &spareseat_engine::Task::new(|_| {})).unwrap();
    }
    let hears = !model.is_empty();
    let wanted = std::env::var("SPARESEAT_TEST_BROWSER").unwrap_or_default();
    let browser = browser::find().into_iter().find(|b| b.name == wanted).map_or(wanted, |b| b.path);
    println!("with {browser:?}");
    let base = Settings { browser, name: "Nora's notes".into(), folder: out.to_string_lossy().into(), height: 720, model, exports: vec!["txt".into(), "vtt".into()], ..settings::load() };
    let only = std::env::var("ONLY").unwrap_or_default();
    for (platform, path, keep, format, source) in [
        (Platform::Meet, "meet", Keep::Video, "mp4", Source::Computer),
        (Platform::Teams, "teams", Keep::Video, "webm", Source::Captions),
        (Platform::Zoom, "zoom", Keep::Sound, "mp4", Source::Computer),
    ] {
        if !path.contains(&only) {
            continue;
        }
        println!("{path}");
        notes.lock().unwrap().clear();
        let s = Settings { keep, format: format.into(), source, ..base.clone() };
        let (m, phases, people) = attend(&s, platform, format!("{url}/{path}"), "9Xy2").await.unwrap();
        let said = notes.lock().unwrap().clone();
        println!("  {said:?}\n  {m:?}");
        assert!([Phase::Opening, Phase::Asking, Phase::Lobby, Phase::Recording, Phase::Writing].iter().all(|p| phases.contains(p)), "{phases:?}");
        let code = if path == "zoom" { "code=9Xy2 " } else { "" };
        assert!(said.contains(&format!("join Nora's notes - recording {code}mic=0 cam=1")), "{said:?}");
        assert!(said.contains(&"microphone silent".into()) && !said.contains(&"untrusted click".into()), "{said:?}");
        assert_eq!(people, [2, 3, 2][["meet", "teams", "zoom"].iter().position(|p| *p == path).unwrap()]);
        assert!((10..=20).contains(&m.seconds), "{}", m.seconds);
        assert_eq!(m.title, ["Weekly budget", "Launch review", "Client call"][["meet", "teams", "zoom"].iter().position(|p| *p == path).unwrap()]);
        // The window is out of sight by now, and the page still has to be drawn.
        let drawn: Vec<_> = said.iter().filter(|n| n.starts_with("drawn")).skip(1).collect();
        assert!(!drawn.is_empty() && drawn.iter().all(|n| n.ends_with(" visible") && n.split(' ').nth(1).unwrap().parse::<u32>().unwrap() > 5), "{said:?}");
        // The speech has to be in the kept sound.
        let mut loud = 0;
        sound::read_wav(Path::new(m.sound.as_ref().unwrap()), |b, _, _| {
            loud += b.iter().any(|x| x.unsigned_abs() > 2000) as u32;
            Ok(())
        })
        .unwrap();
        assert!(loud >= 8, "{loud} seconds with sound");
        let file = m.video.clone().unwrap();
        // The practice page never stands still. A frozen picture would make a small file.
        assert!(std::fs::metadata(&file).unwrap().len() > if keep == Keep::Video { 300_000 } else { 60_000 });
        if let Ok(o) = Command::new("ffprobe").args(["-v", "error", "-show_entries", "stream=codec_type,codec_name,width,height:format=duration", "-of", "compact", &file]).output() {
            let info = String::from_utf8_lossy(&o.stdout).into_owned();
            println!("  {file}\n{info}");
            let length: f32 = info.rsplit("duration=").next().unwrap().trim().parse().unwrap();
            assert!((length - m.seconds as f32).abs() < 2.5, "{length} for {}", m.seconds);
            assert_eq!(info.contains("video"), keep == Keep::Video);
            assert!(info.contains("audio"));
        }
        if source == Source::Captions {
            assert_eq!((m.lines[0].who.as_str(), m.lines[0].text.as_str()), ("Omar", "And so my fellow Americans"));
            assert!(!m.turns.is_empty() && m.turns.iter().all(|t| t.who == "Omar Haddad"), "{:?}", m.turns);
            // The app was closed before any text came, and the text is made later: the names are still there.
            if hears {
                library::save(&Meeting { lines: vec![], ..m.clone() }).unwrap();
                let again = library::write_down(&m.id, &s, &spareseat_engine::Task::new(|_| {})).unwrap();
                println!("  again: {:?}", again.lines);
                assert!(!again.lines.is_empty() && again.lines.iter().all(|l| l.who == "Omar Haddad"), "{:?}", again.lines);
                library::save(&m).unwrap();
            }
        } else if hears {
            let text = m.lines.iter().map(|l| l.text.to_lowercase()).collect::<String>();
            assert!(text.contains("ask not what your country can do for you"), "{text}");
            assert!(m.lines.iter().any(|l| l.who == if path == "meet" { "Sara Ali" } else { "Lina" }), "{:?}", m.lines);
            assert_eq!(m.spoken, "en");
        } else {
            assert_eq!(m.trouble.as_deref(), Some("no-model"));
        }
        if !m.lines.is_empty() {
            assert!(Path::new(&m.folder).join(format!("{}.vtt", m.stem)).exists());
        }
        assert_eq!(library::get(&m.id).unwrap(), m);
        // A new name goes to the files and the folder too.
        let new = library::rename(&m.id, &format!("  Plan: the  new {path} "), &s).unwrap();
        assert_eq!(new.title, format!("Plan: the new {path}"));
        assert!(new.stem.ends_with(&format!("Plan the new {path}")) && new.folder.ends_with(&new.stem), "{new:?}");
        assert!(Path::new(new.video.as_ref().unwrap()).is_file() && !Path::new(&file).exists() && !Path::new(&m.folder).exists());
        assert_eq!(Path::new(&new.folder).join(format!("{}.vtt", new.stem)).exists(), !m.lines.is_empty());
        assert_eq!(library::get(&m.id).unwrap(), new);
        if keep == Keep::Video {
            shrinks(&new, &s).await;
        }
    }
}
