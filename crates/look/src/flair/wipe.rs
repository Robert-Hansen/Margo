//! A new look that spreads over the old one like ink, from the place where it was picked.
use super::*;

pub const SPREAD: f32 = 0.7;

pub struct Look {
    /// What it belongs to. Another screen or profile comes without a wipe.
    pub of: (u64, usize),
    pub name: usize,
    pub old: usize,
    pub at: Option<Instant>,
}

/// What changes its look: a screen on the display, or the main window.
#[derive(Clone, Copy)]
pub enum Part {
    Display,
    Window,
}

pub struct Drop {
    pub at: Instant,
    /// Where it fell on the display and in the window. Unknown ones start in the middle.
    pub from: [Option<[f32; 2]>; 2],
}

pub type Looks = Mutex<[Option<Look>; 2]>;
pub type Drops = Mutex<Option<Drop>>;

#[cfg(not(any(test, feature = "testing")))]
pub fn looks() -> &'static Looks {
    static LOOKS: Looks = Mutex::new([const { None }; 2]);
    &LOOKS
}

#[cfg(not(any(test, feature = "testing")))]
pub fn drop_at() -> &'static Drops {
    static DROP: Drops = Mutex::new(None);
    &DROP
}

// Tests run next to each other, and each one is an app of its own.
#[cfg(any(test, feature = "testing"))]
thread_local! {
    pub static OWN: (&'static Looks, &'static Drops) =
        (Box::leak(Default::default()), Box::leak(Default::default()));
}

#[cfg(any(test, feature = "testing"))]
pub fn looks() -> &'static Looks {
    OWN.with(|own| own.0)
}

#[cfg(any(test, feature = "testing"))]
pub fn drop_at() -> &'static Drops {
    OWN.with(|own| own.1)
}

/// Whether a look is spreading, or about to.
pub fn wiping() -> bool {
    let drop = drop_at().lock().unwrap();
    drop.as_ref()
        .is_some_and(|d| d.at.elapsed().as_secs_f32() < SPREAD + 0.4)
}

/// The old look and a moment to draw in a picture for a check.
pub fn pictured() -> Option<(usize, f32)> {
    if !cfg!(debug_assertions) {
        return None;
    }
    let text = std::env::var("MARGO_WIPE").ok()?;
    let (old, t) = text.split_once(':')?;
    Some((old.parse().ok()?, t.parse().ok()?))
}

/// Notes the look `name` and tells which one it replaces, and how far that has come.
pub fn wiped(part: Part, of: (u64, usize), name: usize) -> Option<(usize, f32)> {
    if let Some(picture) = pictured() {
        return Some(picture);
    }
    let spreads = motion::lively() && wiping();
    let look = &mut looks().lock().unwrap()[part as usize];
    note(look, of, name, spreads)
}

pub fn note(
    look: &mut Option<Look>,
    of: (u64, usize),
    name: usize,
    spreads: bool,
) -> Option<(usize, f32)> {
    let new = || Look {
        of,
        name,
        old: name,
        at: None,
    };
    let look = look.get_or_insert_with(new);
    if look.of != of {
        *look = new()
    }
    if look.name != name {
        look.old = std::mem::replace(&mut look.name, name);
        look.at = spreads.then(Instant::now)
    }
    let t = look.at?.elapsed().as_secs_f32() / SPREAD;
    if t >= 1. {
        look.at = None;
        return None;
    }
    Some((look.old, t))
}

/// The old look over the new one, with a round hole that grows until nothing is left of it.
pub fn over(part: Part, old: El, [w, h]: [f32; 2], t: f32) -> El {
    let from = drop_at()
        .lock()
        .unwrap()
        .as_ref()
        .and_then(|d| d.from[part as usize])
        .map_or([w / 2., h / 2.], |[x, y]| [x.clamp(0., w), y.clamp(0., h)]);
    let far = from[0].max(w - from[0]).hypot(from[1].max(h - from[1]));
    let r = (far + 30.) * ease(t);
    el().absolute(0., 0.)
        .size(w, h)
        .child(old)
        .cutout_circle(from, r, r + 9f32.min(r * 0.4))
        .inert()
        .a11y_hidden()
        .mount_whole()
        .key("old-look")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_picked_look_spreads_and_another_screen_does_not() {
        let mut look = None;
        let mut ask = |of, name| note(&mut look, of, name, true);
        assert!(ask((1, 1), 4).is_none());
        let (old, t) = ask((1, 1), 5).unwrap();
        assert!(old == 4 && t < 0.5);
        assert!(ask((1, 2), 6).is_none());
    }
}
