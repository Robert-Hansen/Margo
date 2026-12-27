//! The window in front on Linux. Only programs on the X server can be seen.
use super::*;

pub fn look() -> Seen {
    if !crate::x11::here() {
        return Seen::Missing;
    }
    let seen = crate::x11::front().and_then(|(_, process, _)| program(process));
    seen.map_or(Seen::Nothing, |file| Seen::Program(title("", &file)))
}

/// Whether only some programs can be seen. Wayland hides its own windows on purpose.
pub fn partly() -> bool {
    std::env::var_os("WAYLAND_DISPLAY").is_some()
}

/// The file of a program. Those for Windows run inside Wine, which names the process after them.
pub fn program(process: u32) -> Option<String> {
    let exe = std::fs::read_link(format!("/proc/{process}/exe")).ok();
    let file = exe.and_then(|p| Some(p.file_stem()?.to_string_lossy().into_owned()));
    file.filter(|f| !f.starts_with("wine")).or_else(|| {
        let name = std::fs::read_to_string(format!("/proc/{process}/comm")).ok()?;
        let name = name.trim();
        Some(name.strip_suffix(".exe").unwrap_or(name).to_owned())
    })
}
