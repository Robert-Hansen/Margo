//! The window in front on macOS, and the app that it belongs to.
use super::*;
use std::path::Path;

/// They are in front while the computer is locked or shows its screensaver.
const LOCKED: [&str; 2] = ["loginwindow", "ScreenSaverEngine"];

pub fn look() -> Seen {
    let path = crate::mac::front().and_then(|(process, _)| crate::mac::program(process));
    let name = path.as_deref().and_then(app);
    name.filter(|name| !LOCKED.contains(&name.as_str()))
        .map_or(Seen::Nothing, Seen::Program)
}

/// Whether only some programs can be seen.
pub fn partly() -> bool {
    false
}

/// The app around a program, or its file when there is none.
fn app(path: &Path) -> Option<String> {
    let mut parts = path.components().map(|part| Path::new(part.as_os_str()));
    let around = parts.find(|part| part.extension().is_some_and(|end| end == "app"));
    let name = around.unwrap_or(path).file_stem()?;
    Some(name.to_string_lossy().into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn programs_have_the_name_of_their_app() {
        let name = |path: &str| app(Path::new(path)).unwrap();
        let editor = "/Applications/Code Editor.app/Contents/Frameworks/Helper.app/Helper";
        assert_eq!(name(editor), "Code Editor");
        assert_eq!(name("/usr/bin/tool"), "tool");
    }
}
