//! The keyboard for the fields of Music on the touch display.
use super::*;
use margo_ui_kit::keyboard::{Key, Keyboard};

fn keys(m: &State) -> Keyboard {
    let local = m.local_search();
    let name = if local {
        t!("common-done")
    } else {
        t!("common-search")
    };
    let ready = local || !m.input().text.is_empty();
    Keyboard::new(name, ready, |s, key| press(&mut s.ytm, key)).digits(m.digits)
}

fn press(m: &mut State, key: Key) {
    match key {
        Key::Digits => m.digits ^= true,
        Key::Done => m.search(),
        _ => {
            let mut text = m.input().text.clone();
            key.write(&mut text);
            *m.input_mut() = rune::TextEdit::new(text)
        }
    }
}

pub fn keyboard(m: &State, w: f32, u: f32) -> El {
    keys(m).high(w, u)
}

pub fn low_keyboard(m: &State, w: f32, h: f32, u: f32) -> El {
    keys(m).low(w, h, u)
}
