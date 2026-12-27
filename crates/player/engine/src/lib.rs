//! What every part of the player shares.
pub mod audio;
pub mod catalog;
pub mod equalizer;
pub mod shape;
pub mod tries;
pub mod vault;

pub use margo_language::{self as language, id, t};
use serde_json::Value;
use std::io::{self, Write};

/// Tells Margo what happened, as one line of JSON.
pub fn emit(event: Value) -> io::Result<()> {
    writeln!(io::stdout().lock(), "{event}")
}

/// Follow the language of the app when it changes. It starts with the one it was told.
pub fn follow_language(m: &Value) {
    if m["op"] == "language"
        && let Some(tag) = m["tag"].as_str()
    {
        language::choose(tag)
    }
}

/// A square picture as the hexadecimal colors the app reads.
pub fn pixels(bytes: &[u8], size: u32) -> Option<String> {
    sized(bytes, size, size)
}

/// The same for a picture of any shape. What does not fit is cut off.
pub fn sized(bytes: &[u8], w: u32, h: u32) -> Option<String> {
    use std::fmt::Write;

    let img = image::load_from_memory(bytes)
        .ok()?
        .resize_to_fill(w, h, image::imageops::FilterType::Triangle)
        .into_rgba8();
    let mut out = String::with_capacity((w * h * 8) as usize);
    for byte in img.as_raw() {
        write!(out, "{byte:02x}").ok()?
    }
    Some(out)
}
