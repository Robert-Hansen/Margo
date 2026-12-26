pub use margo_ui_timers::setup::*;

use super::t;

pub fn chord(ev: &rune::KeyEvent) -> Option<Chord> {
    use rune::Key;

    let vk = match &ev.key {
        Key::Left => 37,
        Key::Up => 38,
        Key::Right => 39,
        Key::Down => 40,
        Key::Command(c) if c.is_ascii_alphanumeric() => c.to_ascii_uppercase() as u32,
        Key::Text(t) if t.len() == 1 && t.as_bytes()[0].is_ascii_alphanumeric() => {
            t.as_bytes()[0].to_ascii_uppercase() as u32
        }
        _ => return None,
    };
    let mods = (ev.mods.alt as u32) | ((ev.mods.cmd as u32) << 1) | ((ev.mods.shift as u32) << 2);
    Some((mods, vk))
}

pub fn describe((mods, vk): Chord) -> String {
    if vk == 0 {
        return t!("folder-add-shortcut").into();
    }
    let mut parts = Vec::new();
    if mods & 2 != 0 {
        parts.push(MOD)
    }
    if mods & 1 != 0 {
        parts.push(ALT)
    }
    if mods & 4 != 0 {
        parts.push("Shift")
    }
    let name = match vk {
        188 => ",".into(),
        191 => "/".into(),
        37 => t!("folder-key-left").to_owned(),
        39 => t!("folder-key-right").into(),
        38 => t!("folder-key-up").into(),
        40 => t!("folder-key-down").into(),
        _ => char::from_u32(vk).unwrap_or('?').to_string(),
    };
    parts.push(&name);
    parts.join(" + ")
}
