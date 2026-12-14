//! Cold-start marks: process start → first frame → root mounted (stderr).
use std::sync::{atomic::{AtomicBool, Ordering}, OnceLock};
use std::time::Instant;

static START: OnceLock<Instant> = OnceLock::new();
static FIRST: AtomicBool = AtomicBool::new(false);
/// Quit after the root mounted and the first list arrived (cold-start runs).
pub static EXIT_WHEN_READY: AtomicBool = AtomicBool::new(false);

pub fn start() {
    START.get_or_init(Instant::now);
}

pub fn mark(what: &str) {
    if let Some(start) = START.get() {
        eprintln!("[timing] {what}: {} ms", start.elapsed().as_millis());
    }
}

pub fn first_frame(_cx: &mut gpui::App) {
    if !FIRST.swap(true, Ordering::Relaxed) {
        mark("first frame");
    }
}

/// `--prompt TEXT`: sent once the root is mounted (demo/screenshot runs).
pub static AUTO_PROMPT: OnceLock<String> = OnceLock::new();
