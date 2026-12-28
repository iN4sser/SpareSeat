//! Joins meetings in a browser window, records them and writes down what was said.
//! Everything happens on this computer.
mod away;
pub mod browser;
mod cdp;
mod compress;
pub mod export;
pub mod hear;
pub mod library;
pub mod link;
pub mod models;
pub mod picture;
mod relay;
pub mod session;
pub mod settings;
pub mod sound;

/// Errors are short codes. `spareseat_shared::text::error` turns them into sentences.
pub type Result<T> = std::result::Result<T, String>;

use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering::Relaxed},
};
/// Long work that can be watched and cancelled.
#[derive(Clone)]
pub struct Task {
    pub cancel: Arc<AtomicBool>,
    progress: Arc<dyn Fn(f32) + Send + Sync>,
}
impl Task {
    pub fn new(progress: impl Fn(f32) + Send + Sync + 'static) -> Self {
        Task { cancel: Default::default(), progress: Arc::new(progress) }
    }
    pub fn check(&self) -> Result<()> {
        if self.cancel.load(Relaxed) { Err("cancelled".into()) } else { Ok(()) }
    }
    pub fn progress(&self, p: f32) {
        (self.progress)(p.clamp(0., 1.))
    }
}

pub(crate) fn token() -> String {
    let mut b = [0u8; 16];
    getrandom::fill(&mut b).expect("the system gives random numbers");
    b.iter().map(|b| format!("{b:02x}")).collect()
}
