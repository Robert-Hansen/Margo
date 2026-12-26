//! The keyboard on the touch display, for everything that takes text there.
use super::*;
use std::rc::Rc;

const LETTERS: [&str; 3] = ["qwertyuiop", "asdfghjkl", "zxcvbnmæøå"];
const DIGITS: &str = "1234567890";
const SIGNS: [&str; 2] = ["-/:;()&@\"'", ".,?!#+*%=_"];

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Key {
    Letter(char),
    Delete,
    /// Digits and signs take the place of the letters, or the other way round.
    Digits,
    Done,
}

impl Key {
    /// Does to a text what the key says.
    pub fn write(self, text: &mut String) {
        match self {
            Self::Letter(c) => text.push(c),
            Self::Delete => {
                text.pop();
            }
            Self::Digits | Self::Done => {}
        }
    }
}

pub struct Keyboard {
    /// The name of the key that ends it, and whether that would do something.
    done: &'static str,
    ready: bool,
    digits: bool,
    press: Rc<dyn Fn(&mut Deck, Key)>,
}

impl Keyboard {
    pub fn new(done: &'static str, ready: bool, press: impl Fn(&mut Deck, Key) + 'static) -> Self {
        Self {
            done,
            ready,
            digits: false,
            press: Rc::new(press),
        }
    }

    pub fn digits(self, digits: bool) -> Self {
        Self { digits, ..self }
    }

    fn key(&self, name: &str, w: f32, h: f32, key: Key) -> El {
        let press = self.press.clone();
        let active = key == Key::Done && self.ready;
        plain(name, w, h, active, move |s| press(s, key))
    }

    fn lines(&self, lines: &[&str], w: f32, h: f32, gap: f32) -> Vec<El> {
        let one = (w - gap * 9.) / 10.;
        let line = |line: &&str| {
            let keys = line
                .chars()
                .map(|c| self.key(&c.to_string(), one, h, Key::Letter(c)));
            row().w(w).center().gap(gap).children(keys)
        };
        lines.iter().map(line).collect()
    }

    fn delete(&self, w: f32, h: f32) -> El {
        self.key(t!("common-delete"), w, h, Key::Delete)
    }

    fn space(&self, w: f32, h: f32) -> El {
        self.key(t!("media-space"), w, h, Key::Letter(' '))
    }

    fn done(&self, w: f32, h: f32) -> El {
        self.key(self.done, w, h, Key::Done)
    }

    pub fn high(&self, w: f32, u: f32) -> El {
        let (gap, h) = (8. * u, 63. * u);
        col()
            .w(w)
            .gap(gap)
            .children(self.lines(&LETTERS, w, h, gap))
            .children(self.lines(&[DIGITS], w, h, gap))
            .child(
                row()
                    .gap(gap)
                    .child(self.delete(w * 0.23, h))
                    .child(self.space(w * 0.54 - 2. * gap, h))
                    .child(self.done(w * 0.23, h)),
            )
    }

    /// For low screens: fewer rows with larger keys. Digits take the place of the letters.
    pub fn low(&self, w: f32, h: f32, u: f32) -> El {
        let gap = 8. * u;
        let high = ((h - 3. * gap) / 4.).min(84. * u);
        let above = if self.digits {
            self.lines(&[DIGITS, SIGNS[0], SIGNS[1]], w, high, gap)
        } else {
            self.lines(&LETTERS, w, high, gap)
        };
        let other = if self.digits {
            t!("music-letters")
        } else {
            t!("music-digits")
        };
        let rest = w - 3. * gap;
        let last = row()
            .gap(gap)
            .child(
                self.key(other, rest * 0.13, high, Key::Digits)
                    .key("key-digits"),
            )
            .child(self.space(rest * 0.45, high))
            .child(self.delete(rest * 0.19, high))
            .child(self.done(rest * 0.23, high));
        col().w(w).gap(gap).children(above).child(last)
    }
}

/// One key, or any button that should look like one.
pub fn plain(name: &str, w: f32, h: f32, active: bool, act: impl Fn(&mut Deck) + 'static) -> El {
    el().size(w, h)
        .center()
        .radius(h * 0.32)
        .fill(if active { blue() } else { ink(0.275) })
        .role("button")
        .label(name.to_string())
        .focusable(true)
        .clickable()
        .child(label(
            name,
            h * 0.365,
            if active {
                themes::over(blue())
            } else {
                ink(1.)
            },
        ))
        .on_press(act)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_write() {
        let mut text = String::from("ab");
        for key in [Key::Letter('å'), Key::Delete, Key::Delete, Key::Digits] {
            key.write(&mut text)
        }
        assert_eq!(text, "a");
    }
}
