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

/// The program for Windows that `file` runs, such as `game.exe`. None when it is not Wine.
pub fn inside_wine(process: u32, file: &str) -> Option<String> {
    if !file.starts_with("wine") {
        return None;
    }
    windows_file(&std::fs::read(format!("/proc/{process}/cmdline")).ok()?)
}

/// The first program for Windows in a command, whose parts end in zero.
fn windows_file(command: &[u8]) -> Option<String> {
    let mut parts = command.split(|b| *b == 0).map(String::from_utf8_lossy);
    let path = parts.find(|p| p.to_lowercase().ends_with(".exe"))?;
    path.rsplit(['/', '\\']).next().map(str::to_owned)
}

/// The file of a program. Those for Windows run inside Wine.
pub fn program(process: u32) -> Option<String> {
    let exe = std::fs::read_link(format!("/proc/{process}/exe")).ok();
    let file = exe.and_then(|p| Some(p.file_stem()?.to_string_lossy().into_owned()));
    if let Some(inside) = file.as_ref().and_then(|f| inside_wine(process, f)) {
        let end = inside.len() - ".exe".len();
        return Some(inside[..end].to_owned());
    }
    file.filter(|f| !f.starts_with("wine")).or_else(|| {
        let name = std::fs::read_to_string(format!("/proc/{process}/comm")).ok()?;
        let name = name.trim();
        Some(name.strip_suffix(".exe").unwrap_or(name).to_owned())
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn games_inside_wine_have_their_own_name() {
        let name = |command: &[u8]| windows_file(command);
        let game = Some("Cyberpunk2077.exe".to_owned());
        assert_eq!(name(b"Z:\\games\\bin\\Cyberpunk2077.exe\0-dx12\0"), game);
        assert_eq!(
            name(b"/usr/bin/wine64\0/home/a b/Cyberpunk2077.exe\0"),
            game
        );
        assert_eq!(name(b"C:\\Old\\GAME.EXE\0").as_deref(), Some("GAME.EXE"));
        assert_eq!(name(b"/usr/bin/wineserver\0"), None);
        assert_eq!(name(b""), None);
        assert_eq!(inside_wine(std::process::id(), "margo"), None);
    }
}
