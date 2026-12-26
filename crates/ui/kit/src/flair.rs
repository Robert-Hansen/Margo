//! Short motions that answer a touch or cover a wait: a heart that fills, a bubble that leans,
//! a button that fills while it is held, shapes that shimmer and a button that becomes a bar.
//! Nothing here runs unless one of them is moving on screen.
pub mod swipe;
pub mod wipe;

pub use margo_core::flair::*;
pub use roll::roll;
pub use swipe::Fold;
pub use swipe::Swipe;
pub use swipe::settle;
pub use swipe::shut;
pub use tick::tick;
pub use tick::ticked;
pub use wipe::Part;
pub use wipe::over;
pub use wipe::spill;
pub use wipe::wiped;
pub use wipe::wiping;

use super::*;
use rune::Live;
use std::collections::HashMap;
use themes::motion;

/// `button` only acts after it was held, and fills up meanwhile. Enter acts at once.
pub fn hold(button: El, key: &str, radius: f32, act: impl Fn(&mut Deck) + 'static) -> El {
    let red = oklcha(0.6, 0.21, 25., 0.55);
    let [press, done, shown] = [(); 3].map(|()| key.to_owned());
    let act = std::rc::Rc::new(act);
    let enter = act.clone();
    // This tells a finger what happens, so it stays while other motion is turned off.
    motion::under(button, move |[w, h], shape| {
        let all = HELD.lock().unwrap();
        let held = all.as_ref().and_then(|a| a.get(&shown)).copied();
        let level = posed().or(held.map(|h| h.level())).unwrap_or(0.);
        let more = held.is_some_and(|h| if h.down { level < 1. } else { level > 0. });
        if level <= 0. {
            return (shape, more);
        }
        (shape.fill(part([w, h], radius, level), red), more)
    })
    .on_pressing_change(move |_: &mut Deck, down, _| held(&press, down, false))
    .long_press_delay(HOLD)
    .on_long_press(move |s: &mut Deck, _, tx| {
        held(&done, false, true);
        act(s);
        tx.animated()
    })
    .on_key(move |s: &mut Deck, ev, tx| {
        let go = ev.key == rune::Key::Enter && !tx.key_repeat();
        if go {
            enter(s)
        }
        go
    })
    .key(key.to_owned())
}

/// A switch of the main window. Only a press moves it, so it stands still when it appears.
pub struct Toggle {
    name: String,
    on: bool,
    act: Box<dyn Fn(&mut Deck, &mut Tx)>,
}

impl Toggle {
    pub fn new(name: &str, on: bool) -> Self {
        Self {
            name: name.into(),
            on,
            act: Box::new(|_, _| {}),
        }
    }

    pub fn on_toggle(self, act: impl Fn(&mut Deck) + 'static) -> Self {
        self.on_toggle_with(move |s, _| act(s))
    }

    /// Like `on_toggle`, for what also scrolls or moves the keyboard.
    pub fn on_toggle_with(mut self, act: impl Fn(&mut Deck, &mut Tx) + 'static) -> Self {
        self.act = Box::new(act);
        self
    }

    pub fn build(self, k: &Kit) -> El {
        let Self { name, on, act } = self;
        // One that was pressed long ago shows its place at once.
        KNOBS
            .lock()
            .unwrap()
            .get_or_insert_default()
            .retain(|_, k| k.pressed.elapsed() < Duration::from_secs(3));
        let (shown, pressed) = (name.clone(), name.clone());
        let (off, full) = (k.c.layer_04, brand());
        let look = motion::brief(move |_, shape| {
            if let Some(t) = posed() {
                let mut knob = Knob::resting(!on);
                knob.step(on, t);
                return (slide(shape, knob.left[0], knob.right[0], off, full), false);
            }
            let mut all = KNOBS.lock().unwrap();
            let Some(knob) = all.as_mut().and_then(|a| a.get_mut(&shown)) else {
                let place = on as u8 as f32;
                return (slide(shape, place, place, off, full), false);
            };
            let seconds = knob.drawn.elapsed().as_secs_f32().min(0.05);
            knob.drawn = Instant::now();
            knob.step(on, seconds);
            let more = !knob.rests(on);
            if !more {
                *knob = Knob {
                    pressed: knob.pressed,
                    ..Knob::resting(on)
                }
            }
            (slide(shape, knob.left[0], knob.right[0], off, full), more)
        });
        el().size(TRACK[0], TRACK[1])
            .radius(TRACK[1] / 2.)
            .role("switch")
            .label(name)
            .checked(on)
            .focusable(true)
            .child(look)
            .on_press(move |s: &mut Deck, tx: &mut Tx| {
                let mut all = KNOBS.lock().unwrap();
                let knob = all
                    .get_or_insert_default()
                    .entry(pressed.clone())
                    .or_insert_with(|| Knob::resting(on));
                knob.pressed = Instant::now();
                drop(all);
                act(s, tx)
            })
    }
}
