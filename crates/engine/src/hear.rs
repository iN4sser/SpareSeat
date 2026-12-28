//! Turns speech into text with Whisper, on this computer.
use crate::{Result, sound::RATE};
use spareseat_shared::{Line, Settings, Turn};
use std::{
    ffi::c_void,
    path::Path,
    sync::{
        Arc, Once,
        atomic::{AtomicBool, AtomicU32, Ordering::Relaxed},
        mpsc,
    },
    thread::JoinHandle,
    time::{Duration, Instant},
};
use whisper_rs::{FullParams, SamplingStrategy, WhisperContext, WhisperContextParameters};

const FRAME: usize = 480;
const LONGEST: usize = 28 * RATE as usize;

/// A stretch of speech and when it began, in samples.
#[derive(Clone)]
pub struct Piece {
    pub start: u64,
    pub data: Vec<f32>,
}
/// Cuts the sound where people pause, and drops silence.
#[derive(Default)]
pub struct Cutter {
    rest: Vec<f32>,
    buf: Vec<f32>,
    levels: Vec<(f32, bool)>,
    start: u64,
    quiet: usize,
    voiced: usize,
    floor: f32,
}
impl Cutter {
    pub fn push(&mut self, samples: &[f32], out: &mut Vec<Piece>) {
        self.rest.extend_from_slice(samples);
        let rest = std::mem::take(&mut self.rest);
        let frames = rest.chunks_exact(FRAME);
        self.rest = frames.remainder().to_vec();
        for f in frames {
            let level = (f.iter().map(|s| s * s).sum::<f32>() / FRAME as f32).sqrt();
            self.floor = if level < self.floor { level } else { self.floor + (level - self.floor) * 0.002 };
            let speech = level > (self.floor * 3.).clamp(0.0035, 0.02);
            self.buf.extend_from_slice(f);
            self.levels.push((level, speech));
            if speech {
                self.quiet = 0;
                self.voiced += 1;
            } else {
                self.quiet += 1;
            }
            let seconds = |n: usize| n * FRAME / RATE as usize;
            if self.voiced == 0 {
                // Keeps a third of a second, so the first word is whole.
                let extra = self.levels.len().saturating_sub(10);
                self.drop_front(extra);
            } else if self.buf.len() >= LONGEST {
                let from = self.levels.len() - 130;
                let at = (from..self.levels.len()).min_by(|a, b| self.levels[*a].0.total_cmp(&self.levels[*b].0)).unwrap_or(from);
                self.cut(at + 1, out);
            } else if self.quiet >= 40 || (self.quiet >= 16 && seconds(self.levels.len()) >= 12) {
                self.cut(self.levels.len(), out);
            }
        }
    }
    pub fn finish(&mut self, out: &mut Vec<Piece>) {
        self.cut(self.levels.len(), out);
    }
    fn drop_front(&mut self, frames: usize) {
        self.buf.drain(..frames * FRAME);
        self.levels.drain(..frames);
        self.start += (frames * FRAME) as u64;
    }
    fn cut(&mut self, frames: usize, out: &mut Vec<Piece>) {
        if self.levels[..frames].iter().filter(|l| l.1).count() >= 5 {
            out.push(Piece { start: self.start, data: self.buf[..frames * FRAME].to_vec() });
        }
        self.drop_front(frames);
        self.voiced = self.levels.iter().filter(|l| l.1).count();
        self.quiet = self.levels.iter().rev().take_while(|l| !l.1).count();
    }
}

/// Who spoke when. Filled during the meeting, read when a line is ready.
#[derive(Default)]
pub struct Voices {
    /// Loudness of the meeting and of the microphone, ten times a second.
    pub levels: Vec<(f32, f32)>,
    pub turns: Vec<Turn>,
    /// What to call the person at the microphone.
    pub me: String,
}
impl Voices {
    pub fn hear(&mut self, samples: &[i16], channels: usize) {
        for b in samples.chunks(RATE as usize / 10 * channels) {
            let loud = |c: usize| {
                let n = (b.len() / channels).max(1) as f32;
                (b.iter().skip(c).step_by(channels).map(|s| (*s as f32 / 32768.).powi(2)).sum::<f32>() / n).sqrt()
            };
            self.levels.push((loud(0), if channels > 1 { loud(1) } else { 0. }));
        }
    }
    pub fn who(&self, start: f32, end: f32) -> String {
        let range = (start * 10.) as usize..((end * 10.).ceil() as usize).min(self.levels.len());
        let (them, me) = self.levels.get(range).unwrap_or(&[]).iter().fold((0., 0.), |s, l| (s.0 + l.0, s.1 + l.1));
        if me > them * 1.5 && me > 0.02 {
            return self.me.clone();
        }
        let mut time: Vec<(&str, f32)> = Vec::new();
        for t in &self.turns {
            let shared = t.to.min(end) - t.from.max(start);
            // The page is a little early or late now and then, so the nearest name counts too, but far less.
            let weight = if shared > 0. { 10. + shared } else { 2. + shared };
            if weight > 0. {
                match time.iter_mut().find(|x| x.0 == t.who) {
                    Some(x) if weight > 10. && x.1 > 10. => x.1 += shared,
                    Some(x) => x.1 = x.1.max(weight),
                    None => time.push((&t.who, weight)),
                }
            }
        }
        time.into_iter().max_by(|a, b| a.1.total_cmp(&b.1)).map(|x| x.0.to_owned()).unwrap_or_default()
    }
    /// The meeting shows somebody as speaking. Looks that follow each other make one turn.
    pub fn show(&mut self, from: f32, to: f32, who: &str) {
        let from = from.max(0.);
        match self.turns.last_mut() {
            Some(t) if t.who == who && from - t.to < 1.5 => t.to = to.max(t.to),
            _ => self.turns.push(Turn { from, to, who: who.to_owned() }),
        }
    }
}

/// Sentences that Whisper learned from video subtitles and says when nobody speaks.
const GHOSTS: [&str; 14] = [
    "ترجمة نانسي قنقر",
    "اشتركوا في القناة",
    "شكرا على المشاهدة",
    "شكرا للمشاهدة",
    "thanks for watching",
    "thank you for watching",
    "please subscribe",
    "legendas pela comunidade amaraorg",
    "obrigado por assistir",
    "subtítulos realizados por la comunidad de amaraorg",
    "gracias por ver el video",
    "soustitres réalisés para la communauté damaraorg",
    "untertitel der amaraorgcommunity",
    "vielen dank fürs zuschauen",
];
fn ghost(text: &str) -> bool {
    let plain: String = text.to_lowercase().chars().filter(|c| c.is_alphabetic() || *c == ' ').collect();
    let plain = plain.trim();
    plain.is_empty() || GHOSTS.contains(&plain)
}

/// Whisper asks this now and then while it works.
unsafe extern "C" fn stopped(end: *mut c_void) -> bool {
    unsafe { &*(end as *const AtomicBool) }.load(Relaxed)
}

/// How to listen.
#[derive(Clone)]
pub struct Way {
    pub spoken: String,
    pub translate: bool,
    pub threads: i32,
    pub hints: String,
    /// The meeting is going on, so catching up matters more than the last bit of care.
    pub live: bool,
}
impl Way {
    pub fn new(s: &Settings) -> Self {
        let cores = std::thread::available_parallelism().map_or(4, |n| n.get()) as i32;
        // Leaves room for the meeting itself.
        let threads = if s.threads > 0 { s.threads as i32 } else { (cores * 3 / 4).clamp(1, 12) };
        Way { spoken: s.spoken.clone(), translate: s.translate, threads, hints: s.hints.clone(), live: false }
    }
}

/// Writes in the background while the meeting goes on.
pub struct Writer {
    pieces: Option<mpsc::Sender<Piece>>,
    /// Milliseconds of speech that still wait.
    behind: Arc<AtomicU32>,
    stop: Arc<AtomicBool>,
    stopped: Option<Instant>,
    thread: Option<JoinHandle<Result<String>>>,
}
impl Writer {
    pub fn start(model: &Path, way: Way, mut each: impl FnMut(f32, f32, String) + Send + 'static) -> Writer {
        let (tx, rx) = mpsc::channel::<Piece>();
        let (behind, stop) = (Arc::new(AtomicU32::new(0)), Arc::new(AtomicBool::new(false)));
        let (model, late, end) = (model.to_owned(), behind.clone(), stop.clone());
        let thread = std::thread::spawn(move || {
            static QUIET: Once = Once::new();
            QUIET.call_once(whisper_rs::install_logging_hooks);
            let context = WhisperContext::new_with_params(&model, WhisperContextParameters::default()).map_err(|_| "model")?;
            let mut state = context.create_state().map_err(|_| "model")?;
            let (mut heard, mut last, mut waiting) = (Vec::<(String, f32)>::new(), Vec::<String>::new(), None);
            let mut failed = false;
            // Finding the language takes as long as the rest, so what is known serves for a few pieces.
            let mut known = (String::new(), 0);
            while let Some(mut p) = waiting.take().or_else(|| rx.recv().ok()) {
                // Several short pieces cost as much as one long one, so what waits is joined.
                while let Ok(next) = rx.try_recv() {
                    let gap = (next.start - p.start) as usize;
                    if gap + next.data.len() > LONGEST {
                        waiting = Some(next);
                        break;
                    }
                    p.data.resize(gap.max(p.data.len()), 0.);
                    p.data.extend(next.data);
                }
                if end.load(Relaxed) {
                    return Err("cancelled".into());
                }
                let length = p.data.len() as f32 / RATE as f32;
                let begin = p.start as f32 / RATE as f32;
                // Whisper refuses sound shorter than a second.
                p.data.resize(p.data.len().max(RATE as usize * 11 / 10), 0.);
                let hurry = late.load(Relaxed) as f32 > (length + 20.) * 1000.;
                let mut f = FullParams::new(if way.live && hurry { SamplingStrategy::Greedy { best_of: 1 } } else { SamplingStrategy::BeamSearch { beam_size: 5, patience: -1. } });
                f.set_n_threads(way.threads);
                let reuse = way.spoken == "auto" && hurry && (1..6).contains(&known.1);
                f.set_language(Some(if reuse { &known.0 } else { &way.spoken }));
                f.set_translate(way.translate);
                f.set_no_context(true);
                f.set_suppress_nst(true);
                f.set_print_progress(false);
                f.set_print_realtime(false);
                f.set_print_timestamps(false);
                f.set_print_special(false);
                if !way.hints.trim().is_empty() {
                    f.set_initial_prompt(&way.hints.replace('\0', " "));
                }
                // whisper-rs has a safe version of this, but in 0.16 it reads the wrong memory.
                // `end` lives longer than the call that uses the pointer.
                unsafe {
                    f.set_abort_callback(Some(stopped));
                    f.set_abort_callback_user_data(Arc::as_ptr(&end) as *mut c_void);
                }
                let done = state.full(f, &p.data);
                late.fetch_sub(late.load(Relaxed).min((length * 1000.) as u32), Relaxed);
                if end.load(Relaxed) {
                    return Err("cancelled".into());
                }
                if done.is_err() {
                    failed = true;
                    continue;
                }
                if let Some(l) = whisper_rs::get_lang_str(state.full_lang_id_from_state()) {
                    known = (l.to_owned(), if reuse { known.1 + 1 } else { 1 });
                    match heard.iter_mut().find(|h| h.0 == l) {
                        Some(h) => h.1 += length,
                        None => heard.push((l.into(), length)),
                    }
                }
                for s in state.as_iter() {
                    let text = s.to_str_lossy().map(|t| t.trim().to_owned()).unwrap_or_default();
                    let (a, b) = (s.start_timestamp() as f32 / 100., s.end_timestamp() as f32 / 100.);
                    // Three times the same line is a loop, not a person.
                    if a >= length || s.no_speech_probability() > 0.8 || ghost(&text) || last.iter().filter(|l| **l == text).count() >= 2 {
                        continue;
                    }
                    last.push(text.clone());
                    if last.len() > 2 {
                        last.remove(0);
                    }
                    each(begin + a, begin + b.min(length), text);
                }
            }
            if failed && heard.is_empty() {
                return Err("model".into());
            }
            Ok(heard.into_iter().max_by(|a, b| a.1.total_cmp(&b.1)).map(|h| h.0).unwrap_or_default())
        });
        Writer { pieces: Some(tx), behind, stop, stopped: None, thread: Some(thread) }
    }
    pub fn add(&self, pieces: Vec<Piece>) {
        for p in pieces {
            self.behind.fetch_add((p.data.len() / (RATE as usize / 1000)) as u32, Relaxed);
            if let Some(t) = &self.pieces {
                let _ = t.send(p);
            }
        }
    }
    pub fn behind(&self) -> u32 {
        self.behind.load(Relaxed) / 1000
    }
    /// No more sound will come.
    pub fn close(&mut self) {
        self.pieces = None;
    }
    /// Keeps the lines there are.
    pub fn stop(&mut self) {
        self.stop.store(true, Relaxed);
        self.stopped.get_or_insert_with(Instant::now);
    }
    /// Loading a model and finding the language cannot be broken off, so a stop waits only two seconds.
    /// The thread then ends by itself and writes nothing more.
    pub fn done(&self) -> bool {
        self.stopped.is_some_and(|s| s.elapsed() > Duration::from_secs(2)) || self.thread.as_ref().is_none_or(|t| t.is_finished())
    }
    /// Waits for the last line. Returns the language that was spoken most.
    pub fn finish(mut self) -> Result<String> {
        self.close();
        if self.stopped.is_some() {
            return Err("cancelled".into());
        }
        self.thread.take().map_or(Err("unknown".into()), |t| t.join().map_err(|_| "unknown".to_owned())?)
    }
}
pub fn mix(samples: &[i16], channels: usize) -> Vec<f32> {
    samples.chunks_exact(channels).map(|f| (f.iter().map(|s| *s as f32).sum::<f32>() / 32768.).clamp(-1., 1.)).collect()
}

/// Follows the captions on the page, which grow and scroll away.
#[derive(Default)]
pub struct Captions {
    open: Vec<Line>,
}
impl Captions {
    /// Takes what is on the page now and returns the lines that are complete.
    pub fn see(&mut self, now: f32, shown: &[(String, String)]) -> Vec<Line> {
        let mut kept = vec![false; self.open.len()];
        for (who, text) in shown.iter().filter(|s| !s.1.is_empty()) {
            let found = (0..self.open.len()).rev().filter(|i| *i >= kept.len() || !kept[*i]).find_map(|i| {
                let o = &self.open[i];
                (o.who == *who).then(|| grow(&o.text, text)).flatten().map(|t| (i, t))
            });
            match found {
                Some((i, t)) => {
                    if self.open[i].text != t {
                        self.open[i].text = t;
                        self.open[i].end = now;
                    }
                    if i < kept.len() {
                        kept[i] = true;
                    }
                }
                None => self.open.push(Line { start: (now - 1.).max(0.), end: now, who: who.clone(), text: text.clone() }),
            }
        }
        kept.resize(self.open.len(), true);
        let mut kept = kept.into_iter();
        let (stay, gone) = std::mem::take(&mut self.open).into_iter().partition(|_| kept.next() == Some(true));
        self.open = stay;
        gone
    }
    pub fn finish(&mut self) -> Vec<Line> {
        std::mem::take(&mut self.open)
    }
}
/// The longer text, if the new one goes on from the old one.
fn grow(old: &str, new: &str) -> Option<String> {
    let (a, b): (Vec<_>, Vec<_>) = (old.split_whitespace().collect(), new.split_whitespace().collect());
    let same = a.iter().zip(&b).take_while(|(x, y)| x == y).count();
    // The last words are still being corrected while a person speaks.
    if same > 0 && same + 3 >= a.len().min(b.len()) {
        return Some(if b.len() >= a.len() || same < b.len() { new.to_owned() } else { old.to_owned() });
    }
    // The start has scrolled away.
    (2..=a.len().min(b.len())).rev().find(|n| a[a.len() - n..] == b[..*n]).map(|n| [&a[..], &b[n..]].concat().join(" "))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn tone(seconds: f32) -> Vec<f32> {
        (0..(seconds * 16000.) as usize).map(|i| (i as f32 * 0.2).sin() * 0.3).collect()
    }
    #[test]
    fn cuts_at_pauses() {
        let (mut c, mut out) = (Cutter::default(), vec![]);
        c.push(&vec![0.; 32000], &mut out);
        c.push(&tone(3.), &mut out);
        c.push(&vec![0.; 32000], &mut out);
        c.push(&tone(70.), &mut out);
        c.finish(&mut out);
        assert!((out[0].start as f32 / 16000. - 1.7).abs() < 0.1);
        assert!(out.iter().all(|p| p.data.len() <= LONGEST));
        let total: usize = out.iter().map(|p| p.data.len()).sum();
        assert!((73. ..77.).contains(&(total as f32 / 16000.)), "{total}");
        assert_eq!(out.len(), 4);
    }
    #[test]
    fn silence_gives_nothing() {
        let (mut c, mut out) = (Cutter::default(), vec![]);
        c.push(&vec![0.0005; 160000], &mut out);
        c.finish(&mut out);
        assert!(out.is_empty());
    }
    #[test]
    fn captions_grow_and_scroll() {
        let mut c = Captions::default();
        let s = |w: &str, t: &str| (w.to_owned(), t.to_owned());
        assert!(c.see(1., &[s("Sara", "good morning")]).is_empty());
        assert!(c.see(2., &[s("Sara", "Good morning everyone")]).len() <= 1);
        let mut c = Captions::default();
        c.see(1., &[s("Sara", "Let us start with")]);
        c.see(2., &[s("Sara", "Let us start with the budget for March")]);
        c.see(3., &[s("Sara", "budget for March and then plans"), s("Omar", "Sounds good")]);
        let done = c.see(4., &[s("Omar", "Sounds good")]);
        assert_eq!(done.len(), 1);
        assert_eq!(done[0].text, "Let us start with the budget for March and then plans");
        assert_eq!(c.finish()[0].who, "Omar");
    }
    #[test]
    fn names_follow_the_voice() {
        let mut v = Voices { me: "Me".into(), ..Default::default() };
        v.levels = [vec![(0.2, 0.); 100], vec![(0.01, 0.2); 50]].concat();
        for t in 0..8 {
            v.show(t as f32 * 0.6, t as f32 * 0.6 + 0.6, "Sara");
        }
        v.show(5.5, 8., "Omar");
        assert_eq!(v.turns.len(), 2);
        assert_eq!(v.who(0.5, 4.), "Sara");
        assert_eq!(v.who(5.5, 9.), "Omar");
        assert_eq!(v.who(4., 9.), "Omar");
        assert_eq!(v.who(8.5, 9.5), "Omar");
        assert_eq!(v.who(10.5, 14.), "Me");
        v.levels.clear();
        assert_eq!(v.who(12., 14.), "");
    }
}
