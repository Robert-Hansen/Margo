use super::*;

pub const TYPES: [&str; 10] = [
    id!("widgets-clock"),
    id!("widgets-processor"),
    id!("common-memory"),
    id!("common-volume"),
    id!("widgets-transport"),
    id!("widgets-focus"),
    id!("widgets-calendar"),
    id!("widgets-launch"),
    id!("common-system"),
    id!("widgets-empty"),
];
pub const DEFAULT: [usize; 12] = [0, 1, 4, 3, 6, 5, 7, 2, 8, 1, 2, 9];
pub const HUES: [f32; 8] = [255., 295., 340., 25., 75., 150., 195., 280.];

pub fn ink(l: f32) -> Color {
    themes::shade(l).unwrap_or_else(|| oklcha(l, 0.005, 260., 1.))
}

pub fn accent() -> Color {
    themes::accent().unwrap_or_else(|| oklcha(0.61, 0.2, 255., 1.))
}

pub fn label(t: impl Into<String>, size: f32, c: Color) -> El {
    text(t.into())
        .font(studio::font(size, 600.))
        .color(studio::foreground(c))
}

/// A line that gets a little smaller before it has to fade out at the end.
pub fn fitted(t: &str, size: f32, width: f32, c: Color) -> El {
    let natural = rune_text::measure(t, &[], studio::font(size, 600.), None).0 + 2.;
    let size = size * (width / natural).clamp(0.72, 1.);
    label(t, size, c).max_w(width).truncate_fade()
}

/// The size at which all of a line can be read, `size` at most.
pub fn small_enough(t: &str, size: f32, width: f32) -> f32 {
    size.min(themes::draw::fit(t, 600., width - 2., f32::MAX))
}

pub fn button(name: &str, active: bool, u: f32) -> El {
    el().role("button")
        .label(name.to_string())
        .focusable(true)
        .center()
        .radius(12. * u)
        .size(90. * u, 52. * u)
        .fill(if active { accent() } else { ink(0.375) })
        .child(label(name, 19. * u, ink(0.14)))
}

pub const PAGES: [&str; 3] = [
    id!("screens-live"),
    id!("screens-desk"),
    id!("screens-stats"),
];

/// The colour of the logo.
pub fn brand() -> Color {
    oklcha(0.76, 0.145, 38., 1.)
}

pub fn blue() -> Color {
    themes::accent().unwrap_or_else(|| oklcha(0.567, 0.215, 280., 1.))
}

thread_local! {pub static LIGHT:std::cell::Cell<bool>=const{std::cell::Cell::new(false)};}

pub fn ui(l: f32) -> Color {
    if LIGHT.get() {
        ink(if l < 0.24 {
            0.954
        } else if l < 0.3 {
            0.994
        } else if l < 0.41 {
            0.886
        } else if l < 0.8 {
            0.465
        } else {
            0.218
        })
    } else {
        oklcha(l, if l < 0.7 { 0.006 } else { 0.008 }, 284., 1.)
    }
}

#[cfg(not(windows))]
pub fn refresh_rate(_: Option<&str>) -> Option<u32> {
    None
}

#[cfg(windows)]
pub fn refresh_rate(name: Option<&str>) -> Option<u32> {
    use windows::{Win32::Graphics::Gdi::*, core::HSTRING};

    let mut mode = DEVMODEW {
        dmSize: std::mem::size_of::<DEVMODEW>() as u16,
        ..Default::default()
    };
    // Windows writes the current monitor mode into a correctly sized DEVMODE.
    // SAFETY: `mode` is alive and knows its size. The name ends in zero.
    let ok =
        unsafe { EnumDisplaySettingsW(&HSTRING::from(name?), ENUM_CURRENT_SETTINGS, &mut mode) };
    (ok.as_bool() && mode.dmDisplayFrequency > 1).then_some(mode.dmDisplayFrequency)
}

pub fn screen_name(i: usize) -> String {
    PAGES.get(i).map_or_else(
        || t!("screens-number", number = i + 1),
        |id| language::text(id).into(),
    )
}

pub fn load_names(bytes: &[u8], count: usize) -> Vec<usize> {
    let len = count * 4 + 4;
    if bytes.len() >= len
        && let Some(data) = bytes[bytes.len() - len..].strip_prefix(b"NAME")
    {
        return data
            .as_chunks()
            .0
            .iter()
            .map(|p| u32::from_le_bytes(*p) as usize)
            .collect();
    }
    (0..count).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_long_line_gets_small_enough() {
        let wide = |t: &str, size| rune_text::measure(t, &[], studio::font(size, 600.), None).0;
        for text in ["Now some water?", "Så lidt vand?"] {
            let size = small_enough(text, 20., 118.);
            assert!(wide(text, size) <= 118., "{text}")
        }
        assert_eq!(small_enough("Burp!", 20., 118.), 20.);
    }
}
