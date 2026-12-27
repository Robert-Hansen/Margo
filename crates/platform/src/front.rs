//! Which program is in front, and what people call it.
#[cfg(target_os = "linux")]
#[path = "front/linux.rs"]
mod system;
#[cfg(target_os = "macos")]
#[path = "front/mac.rs"]
mod system;
#[cfg(windows)]
#[path = "front/windows.rs"]
mod system;

pub use system::*;

/// What a look at the window in front tells. It has no `Debug`, so that the name cannot end up
/// in the log by accident.
#[derive(Clone, PartialEq, Eq)]
pub enum Seen {
    /// The name of the program, as people know it. Never the title of its window.
    Program(String),
    /// Only the desktop, or the computer is locked.
    Nothing,
    /// This system does not tell.
    Missing,
}

/// A name for people, from the description of a program or else from its file name.
pub fn title(described: &str, file: &str) -> String {
    let text = described
        .replace(['®', '™'], "")
        .replace("(R)", "")
        .replace("(TM)", "");
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if !text.is_empty() && text.chars().count() <= 40 && !text.to_lowercase().ends_with(".exe") {
        return text;
    }
    let stem = file.strip_suffix(".exe").unwrap_or(file);
    let mut letters = stem.chars();
    letters
        .next()
        .map_or_default(|c| c.to_uppercase().chain(letters).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_for_people() {
        assert_eq!(title("Microsoft® Word", "winword.exe"), "Microsoft Word");
        assert_eq!(title("", "blender.exe"), "Blender");
        assert_eq!(title("setup.exe", "setup.exe"), "Setup");
    }
}
