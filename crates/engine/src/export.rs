//! Transcript files.
use crate::{Result, settings::{lost, patient}};
use spareseat_shared::{Line, Meeting, Settings};
use std::path::{Path, PathBuf};

pub fn stamp(t: f32, comma: char) -> String {
    let ms = (t.max(0.) as f64 * 1000.).round() as u64;
    format!("{:02}:{:02}:{:02}{comma}{:03}", ms / 3_600_000, ms / 60_000 % 60, ms / 1000 % 60, ms % 1000)
}
pub fn clock(t: f32) -> String {
    let s = t.max(0.) as u64;
    if s >= 3600 { format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60) } else { format!("{:02}:{:02}", s / 60, s % 60) }
}
fn safe(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}
/// Lines of one speaker in a row become one paragraph.
fn paragraphs(lines: &[Line]) -> Vec<Line> {
    let mut out: Vec<Line> = Vec::new();
    for l in lines {
        match out.last_mut() {
            Some(p) if p.who == l.who && l.start - p.end < 4. && p.text.len() < 600 => {
                p.text = format!("{} {}", p.text, l.text);
                p.end = l.end;
            }
            _ => out.push(l.clone()),
        }
    }
    out
}
pub fn text(m: &Meeting, kind: &str, stamps: bool) -> Result<String> {
    let head = format!("{} · {}", m.when, clock(m.seconds as f32));
    let row = |l: &Line, bold: &str| {
        let time = if stamps { format!("[{}] ", clock(l.start)) } else { String::new() };
        let who = if l.who.is_empty() { String::new() } else { format!("{bold}{}:{bold} ", l.who) };
        format!("{time}{who}{}", l.text)
    };
    let cue = |l: &Line| if l.who.is_empty() { l.text.clone() } else { format!("{}: {}", l.who, l.text) };
    Ok(match kind {
        "txt" => {
            let body: Vec<_> = paragraphs(&m.lines).iter().map(|l| row(l, "")).collect();
            format!("{}\n{head}\n\n{}\n", m.title, body.join("\n\n"))
        }
        "md" => {
            let body: Vec<_> = paragraphs(&m.lines).iter().map(|l| row(l, "**")).collect();
            format!("# {}\n\n{head}\n\n{}\n", m.title, body.join("\n\n"))
        }
        "srt" => m.lines.iter().enumerate().map(|(i, l)| format!("{}\n{} --> {}\n{}\n\n", i + 1, stamp(l.start, ','), stamp(l.end, ','), cue(l))).collect(),
        "vtt" => {
            let cues: String = m.lines.iter().map(|l| format!("{} --> {}\n{}\n\n", stamp(l.start, '.'), stamp(l.end, '.'), safe(&cue(l)))).collect();
            format!("WEBVTT\n\n{cues}")
        }
        "html" => {
            let rows: String = paragraphs(&m.lines)
                .iter()
                .map(|l| {
                    let time = if stamps { format!("<time>{}</time>", clock(l.start)) } else { String::new() };
                    let who = if l.who.is_empty() { String::new() } else { format!("<b dir=\"auto\">{}</b>", safe(&l.who)) };
                    format!("<section>{time}{who}<p dir=\"auto\">{}</p></section>\n", safe(&l.text))
                })
                .collect();
            format!(
                "<!doctype html>\n<meta charset=\"utf-8\">\n<title>{0}</title>\n<style>body{{max-width:46rem;margin:3rem auto;padding:0 1.5rem;font:16px/1.7 system-ui,sans-serif;color:#13202c}}h1{{line-height:1.3;margin:0}}header p,time{{color:#566878}}section{{margin:1.4rem 0;break-inside:avoid}}time{{font-variant-numeric:tabular-nums;margin-inline-end:.8rem}}p{{margin:.2rem 0}}</style>\n<header><h1 dir=\"auto\">{0}</h1><p>{head}</p></header>\n{rows}",
                safe(&m.title)
            )
        }
        "json" => serde_json::to_string_pretty(&serde_json::json!({ "title": m.title, "platform": m.platform, "started": m.when, "seconds": m.seconds, "language": m.spoken, "lines": m.lines })).map_err(|_| "save")?,
        _ => return Err("unknown".into()),
    })
}
pub fn write(m: &Meeting, kind: &str, stamps: bool) -> Result<PathBuf> {
    let file = Path::new(&m.folder).join(format!("{}.{kind}", m.stem));
    std::fs::create_dir_all(&m.folder).map_err(|e| lost(Path::new(&m.folder), e))?;
    let text = text(m, kind, stamps)?;
    patient(&file, || std::fs::write(&file, &text))?;
    Ok(file)
}
/// Writes every file that the settings ask for.
pub fn all(m: &Meeting, s: &Settings) -> Result<()> {
    if m.lines.is_empty() {
        return Ok(());
    }
    s.exports.iter().try_for_each(|k| write(m, k, s.stamps).map(drop))
}

/// Makes the folder and the start of the file names from the template in the settings.
pub fn place(s: &Settings, title: &str, platform: &str, at: chrono::DateTime<chrono::Local>) -> (PathBuf, String) {
    let base = PathBuf::from(&s.folder);
    let stem = free(&base, s.own_folder, name(s, title, platform, at));
    (if s.own_folder { base.join(&stem) } else { base }, stem)
}
pub fn name(s: &Settings, title: &str, platform: &str, at: chrono::DateTime<chrono::Local>) -> String {
    let name = s
        .file_name
        .replace("{date}", &at.format("%Y-%m-%d").to_string())
        .replace("{time}", &at.format("%H-%M").to_string())
        .replace("{title}", title)
        .replace("{platform}", platform);
    let clean: String = name.chars().map(|c| if c.is_control() || "/\\:*?\"<>|".contains(c) { ' ' } else { c }).collect();
    let clean = clean.split_whitespace().collect::<Vec<_>>().join(" ");
    let clean: String = clean.trim_matches(['.', ' ']).chars().take(90).collect();
    // Names that Windows keeps for itself.
    let kept = ["con", "prn", "aux", "nul"].contains(&clean.to_lowercase().as_str());
    if clean.is_empty() || kept { at.format("%Y-%m-%d %H-%M").to_string() } else { clean.trim_end().to_owned() }
}
/// The same name, or with a number when it is taken.
pub fn free(base: &Path, own_folder: bool, stem: String) -> String {
    let taken = |n: &str| {
        if own_folder {
            base.join(n).exists()
        } else {
            std::fs::read_dir(base).is_ok_and(|d| d.flatten().any(|e| Path::new(&e.file_name()).file_stem().is_some_and(|f| f.to_string_lossy() == n)))
        }
    };
    (1..).map(|i| if i == 1 { stem.clone() } else { format!("{stem} {i}") }).find(|n| !taken(n)).unwrap_or(stem)
}

/// Reads a transcript that Teams, Zoom or Meet made (.vtt or .srt).
pub fn read_captions(text: &str) -> Result<Vec<Line>> {
    let time = |t: &str| -> Option<f32> {
        let t = t.trim().split_whitespace().next()?.replace(',', ".");
        t.split(':').try_fold(0., |s, p| p.parse::<f32>().ok().map(|p| s * 60. + p))
    };
    let mut out = Vec::new();
    let text = text.trim_start_matches('\u{feff}').replace("\r\n", "\n");
    for block in text.split("\n\n") {
        let mut lines = block.lines().skip_while(|l| !l.contains("-->"));
        let Some((a, b)) = lines.next().and_then(|l| l.split_once("-->")) else { continue };
        let (Some(start), Some(end)) = (time(a), time(b)) else { continue };
        let body = lines.collect::<Vec<_>>().join(" ");
        // Teams writes <v Name>words</v>, Zoom writes Name: words.
        let (who, words) = match body.strip_prefix("<v ").and_then(|b| b.split_once('>')) {
            Some((w, t)) => (w.to_owned(), t.replace("</v>", "")),
            None => match body.split_once(": ") {
                Some((w, t)) if w.chars().count() < 40 && !w.contains(['.', '?', ',']) => (w.to_owned(), t.to_owned()),
                _ => (String::new(), body),
            },
        };
        let words = words.replace("&lt;", "<").replace("&gt;", ">").replace("&amp;", "&").trim().to_owned();
        if !words.is_empty() {
            out.push(Line { start, end, who, text: words });
        }
    }
    if out.is_empty() { Err("captions".into()) } else { Ok(out) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use spareseat_shared::Platform;
    fn meeting() -> Meeting {
        let l = |start, end, who: &str, text: &str| Line { start, end, who: who.into(), text: text.into() };
        Meeting {
            id: "x".into(),
            title: "Plan <Q1>".into(),
            platform: Platform::Meet,
            at: 0,
            when: "2026-12-28 10:00".into(),
            seconds: 3700,
            folder: String::new(),
            stem: "plan".into(),
            video: None,
            small: None,
            sizes: [0; 2],
            sound: None,
            spoken: "en".into(),
            lines: vec![l(0., 2., "Sara", "Hello."), l(2.5, 4., "Sara", "Shall we start?"), l(3661.5, 3663., "", "نعم")],
            turns: vec![],
            me: String::new(),
            trouble: None,
        }
    }
    #[test]
    fn every_kind() {
        let m = meeting();
        assert!(text(&m, "txt", true).unwrap().contains("[00:00] Sara: Hello. Shall we start?\n\n[1:01:01] نعم"));
        assert!(text(&m, "srt", true).unwrap().contains("3\n01:01:01,500 --> 01:01:03,000\nنعم"));
        assert!(text(&m, "html", false).unwrap().contains("Plan &lt;Q1&gt;"));
        for kind in ["srt", "vtt"] {
            assert_eq!(read_captions(&text(&m, kind, true).unwrap()).unwrap(), m.lines, "{kind}");
        }
    }
    #[test]
    fn teams_transcript() {
        let l = read_captions("WEBVTT\r\n\r\nid/1-0\r\n00:00:03.123 --> 00:00:05.000\r\n<v Sara Ali>Good\r\nmorning</v>\r\n").unwrap();
        assert_eq!((l[0].who.as_str(), l[0].text.as_str(), l[0].start), ("Sara Ali", "Good morning", 3.123));
    }
    #[test]
    fn names_are_safe() {
        let dir = tempfile::tempdir().unwrap();
        let mut s = Settings { folder: dir.path().to_string_lossy().into(), file_name: "{title}".into(), ..Default::default() };
        let now = chrono::Local::now();
        assert_eq!(place(&s, "../a: b/c?", "Zoom", now).1, "a b c");
        std::fs::create_dir(dir.path().join("Sync")).unwrap();
        assert_eq!(place(&s, "Sync", "Zoom", now).1, "Sync 2");
        s.own_folder = false;
        std::fs::write(dir.path().join("Call.mp4"), "").unwrap();
        assert_eq!(place(&s, "Call", "Zoom", now), (dir.path().to_owned(), "Call 2".into()));
    }
}
