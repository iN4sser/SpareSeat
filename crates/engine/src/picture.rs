//! The guest's profile picture, and the still camera picture made from it.
use crate::{Result, settings};
use image::{DynamicImage, Rgb, RgbImage, RgbaImage, imageops::FilterType};
use std::{
    io::Write,
    path::{Path, PathBuf},
};

pub fn file() -> PathBuf {
    settings::data_dir().join("picture.png")
}
/// Keeps a square copy of the middle of a picture.
pub fn set(from: &Path) -> Result<()> {
    let img = image::ImageReader::open(from).and_then(|r| r.with_guessed_format()).map_err(|_| "picture")?;
    let mut decoder = img.into_decoder().map_err(|_| "picture")?;
    // Photos from phones say which way is up.
    use image::ImageDecoder;
    let turn = decoder.orientation().map_err(|_| "picture")?;
    let mut img = DynamicImage::from_decoder(decoder).map_err(|_| "picture")?;
    img.apply_orientation(turn);
    let (dir, to) = (settings::data_dir(), file());
    std::fs::create_dir_all(&dir).map_err(|e| settings::lost(&dir, e))?;
    let img = img.resize_to_fill(512, 512, FilterType::Lanczos3).to_rgba8();
    settings::patient(&to, || {
        let mut out = std::io::BufWriter::new(std::fs::File::create(&to)?);
        img.write_to(&mut out, image::ImageFormat::Png).map_err(std::io::Error::other)?;
        out.flush()
    })
}
pub fn remove() -> Result<()> {
    let f = file();
    if f.exists() { settings::patient(&f, || std::fs::remove_file(&f)) } else { Ok(()) }
}

const W: u32 = 1280;
const H: u32 = 720;
/// Writes the picture as a camera film: the face in a circle, with a red recording light beside it.
pub fn camera(to: &Path) -> Result<()> {
    if let Some(dir) = to.parent() {
        std::fs::create_dir_all(dir).map_err(|e| settings::lost(dir, e))?;
    }
    let own = image::open(file()).map(|i| i.to_rgba8()).ok();
    let img = compose(own);
    let mut out = std::io::BufWriter::new(settings::patient(to, || std::fs::File::create(to))?);
    let mut frame = Vec::with_capacity((W * H * 3 / 2) as usize);
    let part = |p: &Rgb<u8>, k: [f32; 3], base: f32| (k[0] * p[0] as f32 + k[1] * p[1] as f32 + k[2] * p[2] as f32 + base).round().clamp(0., 255.) as u8;
    frame.extend(img.pixels().map(|p| part(p, [0.2568, 0.5041, 0.0979], 16.)));
    for k in [[-0.1482, -0.291, 0.4392], [0.4392, -0.3678, -0.0714]] {
        for y in (0..H).step_by(2) {
            for x in (0..W).step_by(2) {
                frame.push(part(img.get_pixel(x, y), k, 128.));
            }
        }
    }
    let mut write = || {
        write!(out, "YUV4MPEG2 W{W} H{H} F5:1 Ip A1:1 C420jpeg\n")?;
        for _ in 0..2 {
            out.write_all(b"FRAME\n")?;
            out.write_all(&frame)?;
        }
        out.flush()
    };
    write().map_err(|e| settings::lost(to, e))
}
fn compose(own: Option<RgbaImage>) -> RgbImage {
    const BACK: [f32; 3] = [13., 30., 48.];
    let mut img = RgbImage::from_pixel(W, H, Rgb(BACK.map(|c| c as u8)));
    let mut disc = |cx: f32, cy: f32, r: f32, color: &dyn Fn(u32, u32) -> [f32; 3]| {
        for y in (cy - r - 1.) as u32..=(cy + r + 1.) as u32 {
            for x in (cx - r - 1.) as u32..=(cx + r + 1.) as u32 {
                let cover = (r + 0.5 - ((x as f32 - cx).powi(2) + (y as f32 - cy).powi(2)).sqrt()).clamp(0., 1.);
                if cover > 0. {
                    let (c, p) = (color(x, y), img.get_pixel_mut(x, y));
                    (0..3).for_each(|i| p[i] = (p[i] as f32 * (1. - cover) + c[i] * cover) as u8);
                }
            }
        }
    };
    let (cx, cy, r) = (W as f32 / 2., H as f32 / 2., 210.);
    disc(cx, cy, r + 10., &|_, _| [242., 178., 76.]);
    let face = own.map(|o| image::imageops::resize(&o, 422, 422, FilterType::Lanczos3));
    disc(cx, cy, r, &|x, y| match &face {
        Some(f) => {
            let p = f.get_pixel((x - (cx - 211.) as u32).min(421), (y - (cy - 211.) as u32).min(421));
            let a = p[3] as f32 / 255.;
            [0, 1, 2].map(|i| p[i] as f32 * a + 28. * (1. - a))
        }
        // An empty chair, when there is no picture.
        None => {
            let (x, y) = (x as f32 - cx, y as f32 - cy);
            let back = x.abs() < 62. && (-120. ..10.).contains(&y);
            let seat = x.abs() < 84. && (26. ..58.).contains(&y);
            let legs = (58. ..135.).contains(&y) && (x.abs() - 62.).abs() < 10.;
            if back || seat || legs { [242., 178., 76.] } else { [22., 52., 80.] }
        }
    });
    disc(cx + 160., cy + 160., 44., &|_, _| BACK);
    disc(cx + 160., cy + 160., 32., &|_, _| [232., 60., 54.]);
    img
}

#[cfg(test)]
mod tests {
    #[test]
    fn film_has_the_right_size() {
        // On the first day the folder is not there yet.
        let dir = tempfile::tempdir().unwrap();
        let f = dir.path().join("SpareSeat").join("camera.y4m");
        super::camera(&f).unwrap();
        let head = "YUV4MPEG2 W1280 H720 F5:1 Ip A1:1 C420jpeg\n".len();
        assert_eq!(f.metadata().unwrap().len() as usize, head + 2 * (6 + 1280 * 720 * 3 / 2));
    }
}
