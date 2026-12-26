use super::*;

pub static FEED: std::sync::OnceLock<(
    telemetry::Feed,
    std::sync::mpsc::Sender<telemetry::Change>,
)> = std::sync::OnceLock::new();
