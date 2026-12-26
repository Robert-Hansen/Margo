//! Lets the parts of a widget move from one state to the next instead of jumping.
//! Everything rests in between: a box or a line draws again only until it has arrived.
use super::*;
use rune::{LineCap, Live, Shape, Spring};
use std::{cell::RefCell, collections::HashMap};
use themes::motion;

/// Values that a line has room for.
pub const SPAN: usize = 31;
pub const PACE: Spring = Spring::new(0.55, 0.);
/// How long a line takes to move on by one look.
pub const SCROLL: f32 = 0.7;
/// Things that were away for longer start where they are.
pub const MEMORY_OF: Duration = Duration::from_secs(12);

pub struct Kept<T> {
    pub at: T,
    pub seen: Instant,
}

pub type Held<T> = RefCell<HashMap<String, Kept<T>>>;
thread_local! {
    pub static PLACES: Held<Live<[f32; 4]>> = Default::default();
    pub static FILLS: Held<Live<Color>> = Default::default();
    pub static LINES: Held<Scale> = Default::default();
    pub static AMOUNTS: Held<Live<f32>> = Default::default();
}

/// The preview in the main window is small and draws the whole window along, so it stays still.
pub fn moves() -> bool {
    motion::lively() && motion::here() == motion::Place::Display as usize
}

/// What is remembered under `key`, made by `new` when there is nothing.
pub fn keep<T, R>(
    held: &Held<T>,
    key: &str,
    new: impl FnOnce() -> T,
    act: impl Fn(&mut T) -> R,
) -> R {
    let mut all = held.borrow_mut();
    let now = Instant::now();
    if all.get(key).is_none_or(|k| now - k.seen >= MEMORY_OF) {
        all.retain(|_, k| now - k.seen < MEMORY_OF);
        let at = new();
        all.insert(key.into(), Kept { at, seen: now });
    }
    let kept = all.get_mut(key).expect("it was just put there");
    kept.seen = now;
    act(&mut kept.at)
}

/// Whether something with this key was there a moment ago.
pub fn known(key: &str) -> bool {
    PLACES.with_borrow(|all| all.get(key).is_some_and(|k| k.seen.elapsed() < MEMORY_OF))
}

/// Moves and resizes `el`, whose place in its parent is `to`: x, y, width and height. With
/// `from` it comes in from there, if the widget itself, `home`, was there before.
pub fn place(el: El, key: &str, to: [f32; 4], from: Option<(&str, [f32; 4])>) -> El {
    if !moves() {
        return el;
    }
    let start = from.filter(|(home, _)| known(home)).map_or(to, |f| f.1);
    let live = PLACES.with(|p| {
        keep(
            p,
            key,
            || Live::new(start),
            |live| {
                live.set(to);
                live.clone()
            },
        )
    });
    el.live_rect(live.smooth(PACE))
}

/// Like `place`, for something that a finger holds: it is there at once, and glides on from
/// there when it is let go.
pub fn carry(el: El, key: &str, to: [f32; 4]) -> El {
    if !moves() {
        return el;
    }
    let live = PLACES.with(|p| {
        keep(
            p,
            key,
            || Live::new(to),
            |live| {
                live.snap(to);
                live.clone()
            },
        )
    });
    el.live_rect(live.smooth(PACE))
}

/// Notes that a widget is there, for what comes into it later.
pub fn home(key: &str) {
    if moves() {
        PLACES.with(|p| keep(p, key, || Live::new([0.; 4]), |_| ()))
    }
}

/// A number that follows `to`, for a size or an opacity. None where nothing moves.
pub fn amount(key: &str, to: f32) -> Option<Live<f32>> {
    moves().then(|| {
        AMOUNTS.with(|a| {
            keep(
                a,
                key,
                || Live::new(to),
                |live| {
                    live.set(to);
                    live.clone()
                },
            )
        })
    })
}

/// Fills `el` with a colour that changes softly.
pub fn fill(el: El, key: &str, to: Color) -> El {
    let el = el.fill(to);
    if !moves() {
        return el;
    }
    let live = FILLS.with(|f| {
        keep(
            f,
            key,
            || Live::new(to),
            |live| {
                live.set(to);
                live.clone()
            },
        )
    });
    el.live_fill(live.smooth(PACE))
}

#[derive(Clone, Copy)]
pub struct Scale {
    /// The look that the line shows.
    pub look: usize,
    pub at: Instant,
    pub old: f32,
    pub top: f32,
}

/// A line through the last values.
pub struct Line {
    pub values: Vec<f32>,
    pub color: Color,
}

/// Lines of values from old to new, with `top` as the highest value of the scale. When `look`
/// changes, the lines move on to the left and the scale follows.
pub fn lines(
    key: &str,
    look: usize,
    lines: Vec<Line>,
    top: f32,
    [w, h]: [f32; 2],
    width: f32,
) -> El {
    let now = Instant::now();
    let scale = Scale {
        look,
        at: now.checked_sub(Duration::from_secs(9)).unwrap(),
        old: top,
        top,
    };
    let scale = if moves() {
        LINES.with(|l| {
            keep(
                l,
                key,
                || scale,
                |s| {
                    if s.look != look {
                        *s = Scale {
                            look,
                            at: now,
                            old: s.shown(now),
                            top,
                        }
                    }
                    *s
                },
            )
        })
    } else {
        scale
    };
    let draw = move |t: f32, mut shape: Shape| {
        let (shift, top) = scale.after(t);
        let step = (w - width) / (SPAN - 1) as f32;
        let edge = width / 2. + 1.;
        for line in &lines {
            let n = line.values.len();
            let points: Vec<[f32; 2]> = line
                .values
                .iter()
                .enumerate()
                .map(|(i, v)| {
                    let back = (n - 1 - i) as f32 - shift;
                    let v = (v / top.max(0.001)).clamp(0., 1.);
                    [w - edge - back * step, edge + (h - 2. * edge) * (1. - v)]
                })
                .collect();
            if points.len() > 1 {
                shape = shape.stroke_with(points, false, width, LineCap::Round, line.color)
            }
        }
        shape
    };
    let t = scale.at.elapsed().as_secs_f32();
    let body = el().size(w, h).clip_rounded(0.);
    if t >= SCROLL {
        return body.child(rune::canvas(draw(SCROLL, Shape::new())).size(w, h));
    }
    body.child(motion::brief(move |_, shape| {
        let t = scale.at.elapsed().as_secs_f32();
        (draw(t.min(SCROLL), shape), t < SCROLL)
    }))
}

impl Scale {
    /// How many looks the line still has to go, and its scale, after `t` seconds.
    pub fn after(&self, t: f32) -> (f32, f32) {
        let left = (1. - (t / SCROLL).clamp(0., 1.)).powi(3);
        (left, self.top + (self.old - self.top) * left)
    }

    pub fn shown(&self, now: Instant) -> f32 {
        self.after((now - self.at).as_secs_f32()).1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_moves_on_and_comes_to_rest() {
        let at = Instant::now();
        let s = Scale {
            look: 1,
            at,
            old: 25.,
            top: 50.,
        };
        assert_eq!(s.after(0.), (1., 25.));
        let (left, top) = s.after(SCROLL / 2.);
        assert!(left > 0. && left < 0.5 && top > 25. && top < 50.);
        assert_eq!(s.after(SCROLL), (0., 50.));
        assert_eq!(s.after(99.), (0., 50.));
    }
}
