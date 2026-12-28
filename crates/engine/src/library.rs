//! The recordings that were made, and what can be done with them later.
use crate::{Result, Task, export, hear, models, settings, sound, token};
use spareseat_shared::{Line, Meeting, Platform, Settings, Source, Turn};
use std::{
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    time::Duration,
};

fn dir() -> PathBuf {
    settings::data_dir().join("meetings")
}
fn file(id: &str) -> Result<PathBuf> {
    if id.is_empty() || !id.bytes().all(|b| b.is_ascii_alphanumeric()) {
        return Err("protected".into());
    }
    Ok(dir().join(format!("{id}.json")))
}
pub fn sound_file(id: &str) -> PathBuf {
    settings::data_dir().join("sound").join(format!("{id}.wav"))
}
pub fn save(m: &Meeting) -> Result<()> {
    settings::write(&file(&m.id)?, m)
}
pub fn get(id: &str) -> Result<Meeting> {
    settings::read(&file(id)?).ok_or_else(|| "missing-file".into())
}
/// All meetings, the newest first.
pub fn list() -> Vec<Meeting> {
    let mut l: Vec<Meeting> = std::fs::read_dir(dir()).into_iter().flatten().flatten().filter_map(|e| settings::read(&e.path())).collect();
    l.sort_by_key(|m| std::cmp::Reverse(m.at));
    l
}
pub fn new(s: &Settings, title: &str, platform: Platform) -> Meeting {
    let now = chrono::Local::now();
    let title = title.split_whitespace().collect::<Vec<_>>().join(" ");
    // A page title that says no more than the service does.
    let dull = ["", "meet", "google meet", "zoom", "zoom meeting", "microsoft teams", "microsoft teams meeting", "meeting"].contains(&title.to_lowercase().as_str());
    let title = if dull { format!("{} {}", platform.name(), now.format("%Y-%m-%d")) } else { title };
    let (folder, stem) = export::place(s, &title, platform.name(), now);
    Meeting {
        id: token(),
        title,
        platform,
        at: now.timestamp(),
        when: now.format("%Y-%m-%d %H:%M").to_string(),
        seconds: 0,
        folder: folder.to_string_lossy().into_owned(),
        stem,
        video: None,
        small: None,
        sizes: [0; 2],
        sound: None,
        spoken: String::new(),
        lines: vec![],
        turns: vec![],
        me: String::new(),
        trouble: None,
    }
}
/// Gives a meeting and its files another name.
pub fn rename(id: &str, title: &str, s: &Settings) -> Result<Meeting> {
    let mut m = get(id)?;
    let title: String = title.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(200).collect();
    if title.is_empty() || title == m.title {
        return Ok(m);
    }
    m.title = title;
    save(&m)?;
    // Files that are still being recorded stay where they are.
    let moved = if m.seconds > 0 { move_files(&mut m, s) } else { Ok(()) };
    save(&m)?;
    refresh(&m, s)?;
    moved.map(|_| m)
}
/// The files and the meeting's own folder follow the title. Either all of them move or none.
fn move_files(m: &mut Meeting, s: &Settings) -> Result<()> {
    let old = PathBuf::from(&m.folder);
    let own = old.file_name().is_some_and(|n| n.to_string_lossy() == m.stem);
    let Some(at) = chrono::DateTime::from_timestamp(m.at, 0) else { return Ok(()) };
    let name = export::name(s, &m.title, m.platform.name(), at.with_timezone(&chrono::Local));
    let Some(base) = (if own { old.parent() } else { Some(&*old) }).filter(|_| name != m.stem && old.exists()) else { return Ok(()) };
    let stem = export::free(base, own, name);
    let new = if own { base.join(&stem) } else { old.clone() };
    let shift = |a: &Path, b: &Path| crate::settings::patient(a, || std::fs::rename(a, b)).map_err(|_| String::from("files-in-use"));
    if own {
        shift(&old, &new)?;
    }
    // Only files that carry this meeting's name.
    let files: Vec<(PathBuf, PathBuf)> = std::fs::read_dir(&new)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|f| f.is_file() && carries(f, &m.stem))
        .map(|f| {
            let name = format!("{stem}{}", if carries(&f, &small(&m.stem)) { SMALL } else { "" });
            (f.clone(), new.join(f.extension().map_or(name.clone(), |e| format!("{name}.{}", e.to_string_lossy()))))
        })
        .collect();
    for (i, (a, b)) in files.iter().enumerate() {
        if let Err(e) = shift(a, b) {
            for (a, b) in &files[..i] {
                let _ = std::fs::rename(b, a);
            }
            if own {
                let _ = std::fs::rename(&new, &old);
            }
            return Err(e);
        }
    }
    for v in [&mut m.video, &mut m.small] {
        if let Some(f) = v.as_ref().map(PathBuf::from).filter(|v| v.parent() == Some(&old))
            && let Some((_, to)) = files.iter().find(|x| x.0.file_name() == f.file_name())
        {
            *v = Some(to.to_string_lossy().into_owned());
        }
    }
    m.folder = new.to_string_lossy().into_owned();
    m.stem = stem;
    Ok(())
}
fn bin(files: &[PathBuf]) -> Result<()> {
    #[allow(unused_mut)]
    let mut t = trash::TrashContext::default();
    // The other way asks the person for control over the Finder.
    #[cfg(target_os = "macos")]
    trash::macos::TrashContextExtMacos::set_delete_method(&mut t, trash::macos::DeleteMethod::NsFileManager);
    t.delete_all(files).map_err(|_| "trash".into())
}
const SMALL: &str = " small";
fn small(stem: &str) -> String {
    format!("{stem}{SMALL}")
}
/// True for files with this meeting's name, the smaller copy included.
fn carries(f: &Path, stem: &str) -> bool {
    f.file_stem().is_some_and(|n| n.to_string_lossy() == stem || n.to_string_lossy() == small(stem))
}
/// Makes a smaller copy of the video beside the original.
pub async fn compress(id: &str, least: bool, s: &Settings, task: &Task) -> Result<Meeting> {
    let m = get(id)?;
    let from = m.video.map(PathBuf::from).filter(|v| v.is_file()).ok_or("missing-file")?;
    let browser = crate::browser::choose(&s.browser)?;
    let end = if from.extension().is_some_and(|e| e.eq_ignore_ascii_case("webm")) { "webm" } else { "mp4" };
    let folder = PathBuf::from(&m.folder);
    std::fs::create_dir_all(&folder).map_err(|e| settings::lost(&folder, e))?;
    let part = folder.join(format!("{}.{end}", token()));
    let done = crate::compress::run(&browser, &from, &part, least, task).await;
    let size = |f: &Path| std::fs::metadata(f).map_or(0, |d| d.len());
    let sizes = [size(&from), size(&part)];
    let done = done.and_then(|_| if sizes[1] * 20 > sizes[0] * 19 { Err("small-already".into()) } else { Ok(()) });
    let end = done.and_then(|_| {
        // The meeting may have got a new name meanwhile.
        let mut m = get(id)?;
        let to = Path::new(&m.folder).join(format!("{}.{end}", small(&m.stem)));
        settings::patient(&to, || std::fs::rename(&part, &to))?;
        (m.small, m.sizes) = (Some(to.to_string_lossy().into_owned()), sizes);
        save(&m)?;
        Ok(m)
    });
    if end.is_err() {
        let _ = std::fs::remove_file(&part);
    }
    end
}
/// The smaller copy takes the place of the original, which goes to the trash.
pub fn replace(id: &str) -> Result<Meeting> {
    let mut m = get(id)?;
    let copy = m.small.clone().map(PathBuf::from).filter(|f| f.is_file()).ok_or("missing-file")?;
    let old = m.video.clone().map(PathBuf::from).ok_or("missing-file")?;
    // A file that the person brought in is theirs and stays.
    if old.parent() != Some(Path::new(&m.folder)) || !carries(&old, &m.stem) {
        return Err("protected".into());
    }
    if old.exists() {
        bin(&[old])?;
    }
    let to = Path::new(&m.folder).join(format!("{}.{}", m.stem, copy.extension().unwrap_or_default().to_string_lossy()));
    // The copy counts from here on, even if its name stays.
    m.video = Some(copy.to_string_lossy().into_owned());
    m.small = None;
    save(&m)?;
    if settings::patient(&to, || std::fs::rename(&copy, &to)).is_ok() {
        m.video = Some(to.to_string_lossy().into_owned());
        save(&m)?;
    }
    Ok(m)
}
/// Takes over a new name that the person gave while this meeting was being worked on.
pub fn follow(m: &mut Meeting) {
    if let Ok(now) = get(&m.id) {
        (m.title, m.folder, m.stem, m.video, m.small, m.sizes) = (now.title, now.folder, now.stem, now.video, now.small, now.sizes);
    }
}
/// Corrects one line. An empty text removes it. A new name can go to every line of that speaker.
pub fn edit(id: &str, index: usize, who: &str, words: &str, everywhere: bool, s: &Settings) -> Result<Meeting> {
    let mut m = get(id)?;
    let old = m.lines.get(index).ok_or("unknown")?.who.clone();
    let who = who.trim().to_owned();
    for (i, l) in m.lines.iter_mut().enumerate() {
        if i == index || (everywhere && l.who == old) {
            l.who = who.clone();
        }
    }
    if everywhere && !old.is_empty() {
        for t in m.turns.iter_mut().filter(|t| t.who == old) {
            t.who = who.clone();
        }
        if m.me == old {
            m.me = who.clone();
        }
    }
    m.lines[index].text = words.trim().to_owned();
    m.lines.retain(|l| !l.text.is_empty());
    save(&m)?;
    refresh(&m, s)?;
    Ok(m)
}
/// Writes the transcript files again that are there already.
fn refresh(m: &Meeting, s: &Settings) -> Result<()> {
    for k in spareseat_shared::EXPORTS {
        if Path::new(&m.folder).join(format!("{}.{k}", m.stem)).exists() {
            export::write(m, k, s.stamps)?;
        }
    }
    Ok(())
}
/// Forgets a meeting. Its files go to the trash, never further.
pub fn delete(id: &str) -> Result<()> {
    let m = get(id)?;
    let folder = Path::new(&m.folder);
    let mut files: Vec<PathBuf> = m.video.iter().chain(&m.small).map(PathBuf::from).collect();
    files.extend(spareseat_shared::EXPORTS.iter().map(|k| folder.join(format!("{}.{k}", m.stem))));
    // Only files that carry this meeting's name, inside its own folder.
    files.retain(|f| f.exists() && f.parent() == Some(folder) && carries(f, &m.stem));
    if !files.is_empty() {
        bin(&files)?;
    }
    if folder.file_name().is_some_and(|n| n.to_string_lossy() == m.stem) {
        // Goes only when nothing else is inside.
        let _ = std::fs::remove_dir(folder);
    }
    let _ = std::fs::remove_file(sound_file(id));
    let own = file(id)?;
    crate::settings::patient(&own, || std::fs::remove_file(&own))
}

/// Turns the kept sound of a meeting into text, again if need be.
pub fn write_down(id: &str, s: &Settings, task: &Task) -> Result<Meeting> {
    let mut m = get(id)?;
    let wav = m.sound.clone().map(PathBuf::from).filter(|p| p.exists()).ok_or("no-sound")?;
    let model = models::ready(&s.model).ok_or("no-model")?;
    let lines = Arc::new(Mutex::new(Vec::<Line>::new()));
    let mut voices = hear::Voices { me: m.me.clone(), ..Default::default() };
    if s.names {
        voices.turns = m.turns.clone();
        if voices.turns.is_empty() {
            voices.turns = m.lines.iter().filter(|l| !l.who.is_empty()).map(|l| Turn { from: l.start, to: l.end, who: l.who.clone() }).collect();
        }
    }
    let voices = Arc::new(Mutex::new(voices));
    let (out, names) = (lines.clone(), voices.clone());
    let mut writer = hear::Writer::start(&model, hear::Way::new(s), move |a, b, text| {
        out.lock().unwrap().push(Line { start: a, end: b, who: names.lock().unwrap().who(a, b), text });
    });
    let (mut cutter, mut pieces) = (hear::Cutter::default(), vec![]);
    let read = sound::read_wav(&wav, |block, channels, _| {
        // The second channel is this computer's own microphone.
        voices.lock().unwrap().hear(block, channels as usize);
        cutter.push(&hear::mix(block, channels as usize), &mut pieces);
        task.check()
    });
    if let Err(e) = read {
        writer.stop();
        return Err(e);
    }
    cutter.finish(&mut pieces);
    let total = pieces.iter().map(|p| p.data.len()).sum::<usize>() as f32 / sound::RATE as f32;
    writer.add(pieces);
    writer.close();
    while !writer.done() {
        if task.check().is_err() {
            writer.stop();
        }
        task.progress(1. - writer.behind() as f32 / total.max(1.));
        std::thread::sleep(Duration::from_millis(150));
    }
    m.spoken = writer.finish()?;
    m.lines = std::mem::take(&mut lines.lock().unwrap());
    follow(&mut m);
    m.trouble = m.lines.is_empty().then(|| "no-speech".into());
    save(&m)?;
    export::all(&m, s)?;
    Ok(m)
}

/// Brings in a recording, or a transcript that the meeting service made.
pub fn import(from: &Path, s: &Settings, task: &Task) -> Result<Meeting> {
    let title = from.file_stem().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let mut m = new(s, &title, Platform::File);
    let kind = from.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
    if kind == "vtt" || kind == "srt" {
        let text = std::fs::read(from).map_err(|_| "missing-file")?;
        m.lines = export::read_captions(&String::from_utf8_lossy(&text))?;
        m.seconds = m.lines.last().map_or(0, |l| l.end as u32);
        save(&m)?;
        export::all(&m, s)?;
        return Ok(m);
    }
    if models::ready(&s.model).is_none() {
        return Err("no-model".into());
    }
    let wav = sound_file(&m.id);
    // A third of the bar for reading, the rest for writing.
    let (t, u) = (task.clone(), task.clone());
    let mut first = Task::new(move |p| t.progress(p * 0.2));
    first.cancel = task.cancel.clone();
    let seconds = sound::convert(from, &wav, &first).inspect_err(|_| drop(std::fs::remove_file(&wav)))?;
    m.seconds = seconds as u32;
    m.sound = Some(wav.to_string_lossy().into_owned());
    // The original stays where it is.
    if ["mp4", "m4a", "mp3", "webm", "mov", "wav"].contains(&kind.as_str()) {
        m.video = Some(from.to_string_lossy().into_owned());
    }
    save(&m)?;
    let mut second = Task::new(move |p| u.progress(0.2 + p * 0.8));
    second.cancel = task.cancel.clone();
    let result = write_down(&m.id, s, &second);
    if result.is_err() {
        let _ = delete(&m.id);
    } else if !s.keep_sound {
        forget_sound(&m.id)?;
    }
    result
}
pub fn forget_sound(id: &str) -> Result<()> {
    let mut m = get(id)?;
    let _ = std::fs::remove_file(sound_file(id));
    m.sound = None;
    save(&m)
}
/// True when a transcript will be made from sound.
pub fn listens(s: &Settings) -> bool {
    s.transcribe && s.source == Source::Computer
}
