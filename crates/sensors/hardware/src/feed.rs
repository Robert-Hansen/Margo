use super::*;
use std::sync::atomic::AtomicBool;

/// Whether somebody can see a sensor. The graphics card and Libre Hardware Monitor are only
/// asked then, as each question can start a program.
pub static SEEN: AtomicBool = AtomicBool::new(true);

pub static FEED: std::sync::OnceLock<(
    telemetry::Feed,
    std::sync::mpsc::Sender<telemetry::Change>,
)> = std::sync::OnceLock::new();
