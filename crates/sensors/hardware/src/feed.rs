use super::*;
use std::sync::atomic::AtomicBool;

/// Whether somebody can see a sensor. The graphics card is only asked then, as each question can
/// start a program.
pub static SEEN: AtomicBool = AtomicBool::new(true);

/// The same for Libre Hardware Monitor, which few widgets need.
pub static MONITOR: AtomicBool = AtomicBool::new(true);

/// The same for the drives.
pub static DRIVES: AtomicBool = AtomicBool::new(true);

pub static FEED: std::sync::OnceLock<(
    telemetry::Feed,
    std::sync::mpsc::Sender<telemetry::Change>,
)> = std::sync::OnceLock::new();
