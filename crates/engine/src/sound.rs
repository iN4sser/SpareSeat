//! Sound files: reading any recording, and making recordings easy to seek in.
use crate::{Result, Task, settings::{lost, patient}};
use std::{
    fs::File,
    io::{BufReader, BufWriter, Read, Seek, SeekFrom, Write},
    path::Path,
};
use symphonia::core::{audio::SampleBuffer, codecs::DecoderOptions, errors::Error, formats::FormatOptions, io::MediaSourceStream, meta::MetadataOptions, probe::Hint};

pub const RATE: u32 = 16000;
pub type Wav = hound::WavWriter<BufWriter<File>>;

pub fn wav(file: &Path, channels: u16) -> Result<Wav> {
    if let Some(d) = file.parent() {
        std::fs::create_dir_all(d).map_err(|e| lost(d, e))?;
    }
    let spec = hound::WavSpec { channels, sample_rate: RATE, bits_per_sample: 16, sample_format: hound::SampleFormat::Int };
    hound::WavWriter::create(file, spec).map_err(|e| lost(file, e))
}
/// Reads a WAV of ours in blocks of about a second. Several channels are kept side by side.
pub fn read_wav(file: &Path, mut each: impl FnMut(&[i16], u16, f32) -> Result<()>) -> Result<()> {
    let mut r = hound::WavReader::open(file).map_err(|_| "missing-file")?;
    let (channels, total) = (r.spec().channels, r.len().max(1) as f32);
    let size = RATE as usize * channels as usize;
    let (mut block, mut done) = (Vec::with_capacity(size), 0);
    for s in r.samples::<i16>() {
        block.push(s.map_err(|_| "sound")?);
        if block.len() == size {
            done += size;
            each(&block, channels, done as f32 / total)?;
            block.clear();
        }
    }
    each(&block, channels, 1.)
}

/// Turns any recording the app can read into a WAV of ours. Returns its length in seconds.
pub fn convert(from: &Path, to: &Path, task: &Task) -> Result<f32> {
    let source = MediaSourceStream::new(Box::new(File::open(from).map_err(|_| "missing-file")?), Default::default());
    let mut hint = Hint::new();
    if let Some(e) = from.extension().and_then(|e| e.to_str()) {
        hint.with_extension(e);
    }
    let options = FormatOptions { enable_gapless: true, ..Default::default() };
    let mut format = symphonia::default::get_probe().format(&hint, source, &options, &MetadataOptions::default()).map_err(|_| "sound")?.format;
    let codecs = symphonia::default::get_codecs();
    let (track, mut decoder) = format
        .tracks()
        .iter()
        .find_map(|t| codecs.make(&t.codec_params, &DecoderOptions::default()).ok().map(|d| (t.clone(), d)))
        .ok_or("sound")?;
    let total = track.codec_params.n_frames.unwrap_or(0);
    let mut out = wav(to, 1)?;
    let (mut slow, mut seen, mut written) = (None, 0u64, 0u64);
    loop {
        task.check()?;
        let packet = match format.next_packet() {
            Ok(p) => p,
            Err(Error::IoError(e)) if e.kind() == std::io::ErrorKind::UnexpectedEof => break,
            // A file that was cut off still has everything before the cut.
            Err(_) if written > 0 => break,
            Err(_) => return Err("sound".into()),
        };
        if packet.track_id() != track.id {
            continue;
        }
        let audio = match decoder.decode(&packet) {
            Ok(a) => a,
            Err(Error::DecodeError(_)) => continue,
            Err(_) => break,
        };
        let spec = *audio.spec();
        let mut buf = SampleBuffer::<f32>::new(audio.capacity() as u64, spec);
        buf.copy_interleaved_ref(audio);
        let slow = slow.get_or_insert_with(|| Slower::new(spec.rate));
        for frame in buf.samples().chunks_exact(spec.channels.count().max(1)) {
            seen += 1;
            let mut save = Ok(());
            slow.push(frame.iter().sum::<f32>() / frame.len() as f32, |v| {
                written += 1;
                save = out.write_sample((v.clamp(-1., 1.) * 32767.) as i16);
            });
            save.map_err(|_| "disk")?;
        }
        if total > 0 {
            task.progress(seen as f32 / total as f32);
        }
    }
    out.finalize().map_err(|_| "disk")?;
    if written == 0 { Err("sound".into()) } else { Ok(written as f32 / RATE as f32) }
}
/// Brings any rate to 16 kHz by averaging what falls into each new sample.
struct Slower {
    step: f64,
    at: f64,
    sum: f64,
    weight: f64,
}
impl Slower {
    fn new(rate: u32) -> Self {
        Slower { step: RATE as f64 / rate.max(1) as f64, at: 0., sum: 0., weight: 0. }
    }
    fn push(&mut self, v: f32, mut out: impl FnMut(f32)) {
        let mut left = self.step;
        while self.at + left >= 1. {
            let part = 1. - self.at;
            out(((self.sum + v as f64 * part) / (self.weight + part)) as f32);
            left -= part;
            (self.at, self.sum, self.weight) = (0., 0., 0.);
        }
        self.at += left;
        self.sum += v as f64 * left;
        self.weight += left;
    }
}

/// Browsers write WebM files without a length, and players then cannot jump. This adds it.
pub fn add_length(file: &Path, seconds: f32) -> Result<()> {
    let go = || -> std::io::Result<bool> {
        let mut f = File::open(file)?;
        let mut head = vec![0; 4096];
        let n = f.read(&mut head)?;
        head.truncate(n);
        const INFO: [u8; 4] = [0x15, 0x49, 0xA9, 0x66];
        let Some(at) = head.windows(4).position(|w| w == INFO) else { return Ok(false) };
        let first = head[at + 4];
        let width = first.leading_zeros() as usize + 1;
        let size = head[at + 5..at + 4 + width].iter().fold((first as usize) & (0xff >> width), |a, b| a << 8 | *b as usize);
        let (start, end) = (at + 4 + width, at + 4 + width + size);
        if width > 8 || end > head.len() || head[start..end].windows(3).any(|w| w == [0x44, 0x89, 0x88]) {
            return Ok(false);
        }
        let mut tmp = tempfile::NamedTempFile::new_in(file.parent().unwrap_or(Path::new(".")))?;
        tmp.write_all(&head[..at + 4])?;
        tmp.write_all(&(0x0100_0000_0000_0000u64 | (size + 11) as u64).to_be_bytes())?;
        tmp.write_all(&head[start..end])?;
        // Duration, in the usual unit of a millisecond.
        tmp.write_all(&[0x44, 0x89, 0x88])?;
        tmp.write_all(&(seconds as f64 * 1000.).to_be_bytes())?;
        f.seek(SeekFrom::Start(end as u64))?;
        std::io::copy(&mut BufReader::new(f), &mut tmp)?;
        tmp.persist(file).map_err(|e| e.error)?;
        Ok(true)
    };
    patient(file, go).map(drop)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn slower_keeps_length_and_level() {
        for rate in [8000, 16000, 44100, 48000] {
            let (mut s, mut n, mut sum) = (Slower::new(rate), 0, 0.);
            (0..rate).for_each(|_| {
                s.push(0.5, |v| {
                    n += 1;
                    sum += v;
                })
            });
            assert!((n as i32 - 16000).abs() <= 1, "{rate}: {n}");
            assert!((sum / n as f32 - 0.5).abs() < 1e-3);
        }
    }
}
