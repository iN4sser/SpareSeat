//! The speech models. Each is one download from the makers of whisper.cpp, checked before use.
use crate::{Result, Task, settings};
use sha1::{Digest, Sha1};
use spareseat_shared::Model;
use std::{
    io::{Read, Write},
    path::PathBuf,
    time::Duration,
};

const BASE: &str = "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/";
/// Name, size and the SHA-1 that whisper.cpp publishes in models/README.md.
const LIST: [(&str, u64, &str); 6] = [
    ("tiny", 77_691_713, "bd577a113a864445d4c299885e0cb97d4ba92b5f"),
    ("base", 147_951_465, "465707469ff3a37a2b9b8d8f89f2f99de7299dac"),
    ("small", 487_601_967, "55356645c2b361a969dfd0ef2c5a50d530afd8d5"),
    ("large-v3-turbo-q5_0", 574_041_195, "e050f7970618a659205450ad97eb95a18d69c9ee"),
    ("medium", 1_533_763_059, "fd9727b6e1217c2f614f9b698455c4ffd82463b4"),
    ("large-v3-q5_0", 1_081_140_203, "e6e2ed78495d403bef4b7cff42ef4aaadcfea8de"),
];
pub fn file(id: &str) -> Option<PathBuf> {
    let known = LIST.iter().find(|m| m.0 == id)?;
    Some(settings::data_dir().join("models").join(format!("ggml-{}.bin", known.0)))
}
pub fn ready(id: &str) -> Option<PathBuf> {
    file(id).filter(|f| f.is_file())
}
/// Apple chips run the large model fast enough. Other computers get the small one.
pub fn advised() -> &'static str {
    let cores = std::thread::available_parallelism().map_or(1, |n| n.get());
    if cfg!(all(target_os = "macos", target_arch = "aarch64")) {
        "large-v3-turbo-q5_0"
    } else if cores >= 6 {
        "small"
    } else {
        "base"
    }
}
pub fn list() -> Vec<Model> {
    LIST.iter().map(|(id, bytes, _)| Model { id: id.to_string(), bytes: *bytes, ready: ready(id).is_some(), advised: *id == advised() }).collect()
}
pub fn download(id: &str, task: &Task) -> Result<()> {
    let (_, size, sha) = LIST.iter().find(|m| m.0 == id).ok_or("model")?;
    let to = file(id).ok_or("model")?;
    let dir = to.parent().ok_or("save")?;
    std::fs::create_dir_all(dir).map_err(|e| settings::lost(dir, e))?;
    use ureq::tls::{RootCerts, TlsConfig};
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_connect(Some(Duration::from_secs(15)))
        .timeout_recv_response(Some(Duration::from_secs(30)))
        .user_agent("SpareSeat")
        .tls_config(TlsConfig::builder().root_certs(RootCerts::PlatformVerifier).build())
        .build()
        .into();
    let mut r = agent.get(format!("{BASE}ggml-{id}.bin")).call().map_err(|_| "network")?;
    let mut body = r.body_mut().with_config().limit(4 << 30).reader();
    let mut tmp = tempfile::NamedTempFile::new_in(dir).map_err(|e| settings::lost(dir, e))?;
    let (mut hash, mut done, mut buf) = (Sha1::new(), 0u64, vec![0; 1 << 17]);
    loop {
        task.check()?;
        let n = body.read(&mut buf).map_err(|_| "network")?;
        if n == 0 {
            break;
        }
        hash.update(&buf[..n]);
        tmp.write_all(&buf[..n]).map_err(|_| "disk")?;
        done += n as u64;
        task.progress(done as f32 / *size as f32);
    }
    let got: String = hash.finalize().iter().map(|b| format!("{b:02x}")).collect();
    if got != *sha {
        return Err("checksum".into());
    }
    settings::place(tmp, &to)
}
pub fn remove(id: &str) -> Result<()> {
    match ready(id) {
        Some(f) => settings::patient(&f, || std::fs::remove_file(&f)),
        None => Ok(()),
    }
}
