//! The keyboard on the touch display.
use super::*;

const LETTERS: [&str; 3] = ["qwertyuiop", "asdfghjkl", "zxcvbnmæøå"];
const DIGITS: &str = "1234567890";
const SIGNS: [&str; 2] = ["-/:;()&@\"'", ".,?!#+*%=_"];

fn write(m: &mut State, change: impl FnOnce(&mut String)) {
    let mut text = m.input().text.clone();
    change(&mut text);
    *m.input_mut() = rune::TextEdit::new(text)
}

fn lines(lines: &[&str], w: f32, h: f32, gap: f32) -> Vec<El> {
    let one = (w - gap * 9.) / 10.;
    let line = |line: &&str| {
        let keys = line.chars().map(|c| {
            key(&c.to_string(), one, h, false, move |m| {
                write(m, |t| t.push(c))
            })
        });
        row().w(w).center().gap(gap).children(keys)
    };
    lines.iter().map(line).collect()
}

fn delete(w: f32, h: f32) -> El {
    key(t!("common-delete"), w, h, false, |m| {
        write(m, |t| {
            t.pop();
        })
    })
}

fn space(w: f32, h: f32) -> El {
    key(t!("media-space"), w, h, false, |m| {
        write(m, |t| t.push(' '))
    })
}

fn done(m: &State, w: f32, h: f32) -> El {
    let local = m.local_search();
    let name = if local {
        t!("common-done")
    } else {
        t!("common-search")
    };
    let ready = local || !m.input().text.is_empty();
    key(name, w, h, ready, State::search)
}

pub fn keyboard(m: &State, w: f32, u: f32) -> El {
    let (gap, h) = (8. * u, 63. * u);
    col()
        .w(w)
        .gap(gap)
        .children(lines(&LETTERS, w, h, gap))
        .children(lines(&[DIGITS], w, h, gap))
        .child(
            row()
                .gap(gap)
                .child(delete(w * 0.23, h))
                .child(space(w * 0.54 - 2. * gap, h))
                .child(done(m, w * 0.23, h)),
        )
}

/// For low screens: fewer rows with larger keys. Digits take the place of the letters.
pub fn low_keyboard(m: &State, w: f32, h: f32, u: f32) -> El {
    let gap = 8. * u;
    let high = ((h - 3. * gap) / 4.).min(84. * u);
    let above = if m.digits {
        lines(&[DIGITS, SIGNS[0], SIGNS[1]], w, high, gap)
    } else {
        lines(&LETTERS, w, high, gap)
    };
    let other = if m.digits {
        t!("music-letters")
    } else {
        t!("music-digits")
    };
    let rest = w - 3. * gap;
    let last = row()
        .gap(gap)
        .child(key(other, rest * 0.13, high, false, |m| m.digits ^= true).key("ytm-key-digits"))
        .child(space(rest * 0.45, high))
        .child(delete(rest * 0.19, high))
        .child(done(m, rest * 0.23, high));
    col().w(w).gap(gap).children(above).child(last)
}
