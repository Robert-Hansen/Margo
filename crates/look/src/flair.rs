//! Short motions that answer a touch or cover a wait: a heart that fills, a bubble that leans,
//! a button that fills while it is held, shapes that shimmer and a button that becomes a bar.
//! Nothing here runs unless one of them is moving on screen.
pub mod roll;
pub mod tick;
pub mod wipe;

pub use roll::roll;
pub use tick::tick;
pub use tick::ticked;
pub use wipe::Part;
pub use wipe::over;
pub use wipe::wiped;
pub use wipe::wiping;

use super::*;
use rune::{LineCap, Live, Shape, ShapeGradient, canvas};
use std::{collections::HashMap, f32::consts::PI, sync::Mutex};
use themes::motion;

/// Something that is picked up: it rises a little and its shadow grows. `u` is the size of
/// what it lies on.
pub fn lift(el: El, up: bool, u: f32) -> El {
    let (y, blur, dark, size) = if up {
        (22. * u, 54. * u, 0.5, 1.035)
    } else {
        (0., 0., 0., 1.)
    };
    el.scale(size)
        .scale_motion(rune::Spring::new(0.26, 0.22))
        .shadow(y, blur, Color::BLACK.alpha(dark))
}

pub fn ease(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

/// A moment to draw in a picture for a check.
pub fn posed() -> Option<f32> {
    if cfg!(debug_assertions) {
        std::env::var("MARGO_FLAIR").ok()?.parse().ok()
    } else {
        None
    }
}

pub struct Mark {
    pub on: bool,
    pub at: Option<Instant>,
    pub seen: Instant,
}

pub static MARKS: Mutex<Option<HashMap<String, Mark>>> = Mutex::new(None);

/// Seconds since `on` changed while it was in view. Nothing for something that only just
/// appeared, or while motion is turned off.
pub fn since(key: &str, on: bool) -> Option<f32> {
    if !motion::lively() {
        return None;
    }
    if let Some(t) = posed() {
        return Some(t);
    }
    let now = Instant::now();
    let mut marks = MARKS.lock().unwrap();
    let marks = marks.get_or_insert_default();
    // Screens are built every second, so a longer gap means that it was out of view.
    marks.retain(|_, m| now.duration_since(m.seen) < Duration::from_secs(3));
    let key = format!("{}{key}", motion::here());
    let mark = marks.entry(key).or_insert(Mark {
        on,
        at: None,
        seen: now,
    });
    mark.seen = now;
    if mark.on != on {
        mark.on = on;
        mark.at = Some(now)
    }
    mark.at.map(|at| at.elapsed().as_secs_f32())
}

/// The seconds that go on from `t`, for a drawing that repeats itself.
pub fn clock(t: f32) -> impl Fn() -> f32 {
    let start = Instant::now();
    move || posed().unwrap_or_else(|| t + start.elapsed().as_secs_f32())
}

pub const FILL: f32 = 0.95;
pub const DRAIN: f32 = 0.32;

/// A heart that fills up like a glass when it is given, and runs empty when it is taken back.
pub fn heart(key: &str, given: bool, size: f32, line: Color, full: Color) -> El {
    let end = if given { FILL } else { DRAIN };
    let Some(t) = since(key, given).filter(|t| *t < end) else {
        return if given {
            icons::symbol("heart-filled", size, full)
        } else {
            icons::symbol("heart", size, line)
        };
    };
    let time = clock(t);
    el().size(size, size).child(motion::brief(move |_, shape| {
        let t = time();
        (pour(shape, size, t, given, line, full), t < end)
    }))
}

pub fn pour(shape: Shape, size: f32, t: f32, given: bool, line: Color, full: Color) -> Shape {
    let rise = if given {
        ease(t / 0.62)
    } else {
        1. - ease(t / DRAIN)
    };
    // It swells for a moment once it is full.
    let pop = if given {
        1. + 0.15 * (PI * ((t - 0.55) / 0.4).clamp(0., 1.)).sin()
    } else {
        1.
    };
    let p = size / 32.;
    let place = |[x, y]: [f32; 2]| [(16. + (x - 16.) * pop) * p, (16. + (y - 16.) * pop) * p];
    let level = 28.5 - 25.5 * rise;
    let swell = 2.3 * (PI * rise).sin();
    let surface = |x: f32| level + swell * (x * 0.42 + t * 13.).sin();
    let (mut top, mut low) = (Vec::new(), Vec::new());
    for i in 0..=56 {
        let x = 3.6 + 24.8 * i as f32 / 56.;
        let (a, b) = span(x);
        top.push(place([x, surface(x).clamp(a, b)]));
        low.push(place([x, b]));
    }
    low.reverse();
    top.extend(low);
    let edge: Vec<_> = icons::HEART.into_iter().map(place).collect();
    let shape = if rise > 0. {
        shape.fill(top, full)
    } else {
        shape
    };
    shape.stroke_with(edge, false, 2.4 * p, LineCap::Round, line.mix(full, rise))
}

/// The top and the bottom of the heart at `x`.
pub fn span(x: f32) -> (f32, f32) {
    let (mut top, mut low) = (f32::MAX, f32::MIN);
    for pair in icons::HEART.windows(2) {
        let ([ax, ay], [bx, by]) = (pair[0], pair[1]);
        if x < ax.min(bx) - 0.001 || x > ax.max(bx) + 0.001 {
            continue;
        }
        let ends = if (bx - ax).abs() < 0.001 {
            [ay, by]
        } else {
            [ay + (by - ay) * ((x - ax) / (bx - ax)).clamp(0., 1.); 2]
        };
        for y in ends {
            top = top.min(y);
            low = low.max(y);
        }
    }
    (top, low)
}

pub struct Lean {
    pub live: Live<f32>,
    /// What the finger asks for, and when it last did.
    pub wanted: f32,
    pub asked: Instant,
    pub angle: f32,
    pub turn: f32,
    pub drawn: Instant,
}

pub static LEANS: Mutex<Option<HashMap<String, Lean>>> = Mutex::new(None);
pub const FARTHEST: f32 = 0.5;

impl Lean {
    /// A soft spring towards the wanted angle, which fades once the finger slows down.
    pub fn step(&mut self, seconds: f32, quiet: f32) {
        let wanted = self.wanted * (-quiet / 0.07).exp();
        let seconds = seconds.min(0.1);
        let count = (seconds / 0.004).ceil().max(1.);
        let dt = seconds / count;
        for _ in 0..count as usize {
            self.turn += ((wanted - self.angle) * 340. - self.turn * 19.) * dt;
            self.angle += self.turn * dt;
        }
    }

    pub fn rests(&self) -> bool {
        self.angle.abs() < 0.002 && self.turn.abs() < 0.02 && self.asked.elapsed().as_millis() > 300
    }
}

pub fn lean<T>(key: &str, act: impl FnOnce(&mut Lean) -> T) -> T {
    let mut all = LEANS.lock().unwrap();
    let all = all.get_or_insert_default();
    all.retain(|k, l| k == key || l.asked.elapsed() < Duration::from_secs(60));
    let now = Instant::now();
    act(all.entry(key.into()).or_insert_with(|| Lean {
        live: Live::new(0.),
        wanted: 0.,
        asked: now,
        angle: 0.,
        turn: 0.,
        drawn: now,
    }))
}

/// The finger moves the slider `key` along `width` with this speed.
pub fn drag(key: &str, speed: f32, width: f32) {
    lean(key, |l| {
        l.wanted = (-speed / width.max(1.) * 0.28).clamp(-FARTHEST, FARTHEST);
        l.asked = Instant::now()
    })
}

/// The value above a slider. It leans back while the finger moves, and swings upright after.
pub fn bubble(key: &str, middle: f32, width: f32, value: String, u: f32) -> El {
    let left = (middle - 58. * u).clamp(0., (width - 116. * u).max(0.));
    let tip = (middle - left).clamp(24. * u, 92. * u);
    let paper = ink(0.98);
    let point = canvas(Shape::new().fill(
        [
            [tip - 12. * u, 52. * u],
            [tip + 12. * u, 52. * u],
            [tip, 64. * u],
        ],
        paper,
    ));
    let body = el()
        .key("volume-tip")
        .absolute(left, -62. * u)
        .size(116. * u, 54. * u)
        .center()
        .radius(15. * u)
        .fill(paper)
        .origin(tip / (116. * u), 1.2)
        .child(point.absolute(0., 0.).size(116. * u, 66. * u))
        .child(label(value, 30. * u, ink(0.17)));
    if !motion::lively() {
        return body;
    }
    if let Some(angle) = posed() {
        return body.rotate(-angle * 0.6);
    }
    let live = lean(key, |l| l.live.clone());
    let key = key.to_owned();
    body.live_rotation(&live)
        .child(motion::brief(move |_, shape| {
            let more = lean(&key, |l| {
                let seconds = l.drawn.elapsed().as_secs_f32();
                l.drawn = Instant::now();
                l.step(seconds, l.asked.elapsed().as_secs_f32());
                l.live.set(l.angle);
                !l.rests()
            });
            (shape, more)
        }))
}

/// How long a button that clears something has to be held.
pub const HOLD: Duration = Duration::from_millis(800);

#[derive(Clone, Copy)]
pub struct Held {
    pub down: bool,
    pub from: f32,
    pub at: Instant,
}

impl Held {
    pub fn level(&self) -> f32 {
        let t = self.at.elapsed().as_secs_f32();
        if self.down {
            (self.from + t / HOLD.as_secs_f32()).min(1.)
        } else {
            (self.from - t / 0.22).max(0.)
        }
    }
}

pub static HELD: Mutex<Option<HashMap<String, Held>>> = Mutex::new(None);

pub fn held(key: &str, down: bool, full: bool) {
    let mut all = HELD.lock().unwrap();
    let all = all.get_or_insert_default();
    let from = match all.get(key) {
        _ if full => 1.,
        Some(h) if !down => h.level(),
        _ => 0.,
    };
    let at = Instant::now();
    all.insert(key.into(), Held { down, from, at });
}

/// The left `level` of a shape with round corners.
pub fn part([w, h]: [f32; 2], radius: f32, level: f32) -> Vec<[f32; 2]> {
    let radius = radius.min(w / 2.).min(h / 2.);
    let end = w * level.min(1.);
    let inset = |x: f32| {
        let into = (radius - x.min(w - x)).max(0.);
        radius - (radius * radius - into * into).max(0.).sqrt()
    };
    let across = (0..=48).map(|i| end * i as f32 / 48.);
    let top = across.clone().map(|x| [x, inset(x)]);
    top.chain(across.rev().map(|x| [x, h - inset(x)])).collect()
}

/// A shape in the place of something that is still loading. A light passes over all of them,
/// a little later for a higher `phase`.
pub fn bone(w: f32, h: f32, phase: f32) -> El {
    bone_with(w, h, 9f32.min(h / 2.), phase)
}

/// The same with corners of its own.
pub fn bone_with(w: f32, h: f32, radius: f32, phase: f32) -> El {
    let radius = radius.min(w / 2.).min(h / 2.);
    let (base, light) = (ink(0.26), ink(0.35));
    if !motion::lively() {
        return el().size(w, h).radius(radius).fill(base);
    }
    static START: std::sync::LazyLock<Instant> = std::sync::LazyLock::new(Instant::now);
    el().size(w, h).child(motion::brief(move |_, shape| {
        let t = posed().unwrap_or_else(|| START.elapsed().as_secs_f32());
        let light = sheen(t, phase, w, base, light);
        (
            shape.rounded_rect_gradient([0., 0., w, h], radius, light),
            true,
        )
    }))
}

pub fn sheen(t: f32, phase: f32, w: f32, base: Color, light: Color) -> ShapeGradient {
    let at = (t / 1.5 - phase * 0.16).rem_euclid(1.) * 2.4 - 0.7;
    // A light that is spread too far shows its steps.
    let half = (0.45 * w).min(190.);
    ShapeGradient::linear(
        [at * w - half, 0.],
        [at * w + half, 0.],
        [(0., base), (0.5, light), (1., base)],
    )
}

/// Fades in what took the place of the shapes.
pub fn arrive(el: El) -> El {
    if motion::lively() {
        el.transition(rune::Transition::opacity())
            .enter_in_instant()
    } else {
        el
    }
}

/// Comes in from a little aside, `wait` seconds later.
pub fn come(el: El, [x, y]: [f32; 2], wait: f32) -> El {
    if motion::lively() {
        let aside = rune::Transition::offset(x, y);
        el.transition(aside.combined(rune::Transition::opacity()))
            .enter_in_instant()
            .enter_delay(wait)
    } else {
        el
    }
}

/// Takes the place of another sign in the same button.
pub fn turn(sign: El) -> El {
    if motion::lively() {
        sign.transition(rune::Transition::scale(0.6).allow_small_scale())
            .enter_in_instant()
    } else {
        sign
    }
}

pub const MORPH: f32 = 0.42;

/// A button that turns into a bar while something runs, and back when it ends. `running` is
/// the part of the bar that is full.
pub fn progress(key: &str, name: &str, running: Option<f32>, c: Color, u: f32) -> El {
    let (w, h) = (276. * u, 56. * u);
    let on = running.is_some();
    let t = since(key, on).filter(|t| *t < MORPH);
    let time = clock(t.unwrap_or(MORPH));
    let still = t.is_none();
    let (part, track) = (running.unwrap_or(0.), ink(0.36));
    // The words come once there is room for them.
    let shown = |t: f32| ease((t - MORPH * 0.55) / (MORPH * 0.45));
    let words_live = Live::new(shown(t.unwrap_or(MORPH)));
    let words_seen = words_live.clone();
    let shape = motion::brief(move |_, shape| {
        let t = if still { MORPH } else { time().min(MORPH) };
        words_live.set(shown(t));
        let k = ease(t / MORPH);
        let k = if on { k } else { 1. - k };
        (stretch(shape, u, k, part, c, track), t < MORPH)
    });
    let words = |y: f32, tall: f32, size: f32, c: Color| {
        el().absolute(0., y)
            .size(w, tall)
            .center()
            .live_opacity(&words_seen)
            .child(label(name, size, c))
    };
    el().size(w, h)
        .child(shape)
        .child(if on {
            words(29. * u, 24. * u, 17. * u, ink(0.86))
        } else {
            words(0., h, 19. * u, themes::over(c))
        })
        .label(name.to_owned())
}

pub fn stretch(shape: Shape, u: f32, k: f32, part: f32, c: Color, track: Color) -> Shape {
    let mix = |a: f32, b: f32| (a + (b - a) * k) * u;
    let (w, h) = (mix(146., 276.), mix(56., 14.));
    let (x, y) = ((276. * u - w) / 2., mix(0., 9.));
    let shape = shape.rounded_rect([x, y, w, h], h / 2., c.mix(track, k));
    if k < 1. || part <= 0. {
        return shape;
    }
    shape.rounded_rect([x, y, (w * part.min(1.)).max(h), h], h / 2., c)
}

/// The knob of a switch. Its front edge runs ahead and its back edge follows, so it stretches
/// on the way and can turn back at any point.
#[derive(Clone, Copy)]
pub struct Knob {
    /// How far the left and the right edge have come, and how fast they go.
    pub left: [f32; 2],
    pub right: [f32; 2],
    pub drawn: Instant,
    pub pressed: Instant,
}

impl Knob {
    pub fn resting(on: bool) -> Self {
        let place = [on as u8 as f32, 0.];
        let now = Instant::now();
        Self {
            left: place,
            right: place,
            drawn: now,
            pressed: now,
        }
    }

    pub fn step(&mut self, on: bool, seconds: f32) {
        let goal = on as u8 as f32;
        let count = (seconds / 0.004).ceil().max(1.);
        let dt = seconds / count;
        let (left, right) = if on { (13., 28.) } else { (28., 13.) };
        for _ in 0..count as usize {
            for (edge, pull) in [(&mut self.left, left), (&mut self.right, right)] {
                edge[1] += ((goal - edge[0]) * pull * pull - edge[1] * 2. * pull) * dt;
                edge[0] += edge[1] * dt;
            }
        }
    }

    pub fn rests(&self, on: bool) -> bool {
        let goal = on as u8 as f32;
        [self.left, self.right]
            .iter()
            .all(|e| (e[0] - goal).abs() < 0.004 && e[1].abs() < 0.05)
    }
}

pub static KNOBS: Mutex<Option<HashMap<String, Knob>>> = Mutex::new(None);
pub const TRACK: [f32; 2] = [42., 22.];

pub fn slide(shape: Shape, left: f32, right: f32, off: Color, full: Color) -> Shape {
    let [w, h] = TRACK;
    let (inset, d) = (2.2, h - 4.4);
    let run = w - 2. * inset - d;
    let x = inset + run * left;
    let wide = (d + run * (right - left)).max(d);
    let track = off.mix(full, f32::midpoint(left, right).clamp(0., 1.));
    let shade = |a: f32| oklcha(0.1, 0., 0., a);
    let far = [x - 0.7, inset + 0.5, wide + 1.4, d + 1.2];
    let near = [x - 0.2, inset + 0.4, wide + 0.4, d + 0.5];
    shape
        .rounded_rect([0., 0., w, h], h / 2., track)
        .rounded_rect(far, far[3] / 2., shade(0.1))
        .rounded_rect(near, near[3] / 2., shade(0.12))
        .rounded_rect([x, inset, wide, d], d / 2., oklcha(1., 0., 0., 1.))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_heart_has_one_top_and_one_bottom_everywhere() {
        for i in 0..=56 {
            let (top, low) = span(3.6 + 24.8 * i as f32 / 56.);
            assert!(
                (5. ..=27.).contains(&top) && top <= low && low <= 27.,
                "{i}"
            );
        }
        assert_eq!(span(16.), (9., 27.));
    }

    #[test]
    fn the_bubble_leans_back_and_swings_upright() {
        let now = Instant::now();
        let mut l = Lean {
            live: Live::new(0.),
            wanted: -FARTHEST,
            asked: now,
            angle: 0.,
            turn: 0.,
            drawn: now,
        };
        for _ in 0..30 {
            l.step(1. / 60., 0.);
            assert!(l.angle.abs() < FARTHEST * 1.4);
        }
        assert!(l.angle < -0.4);
        for i in 0..90 {
            l.step(1. / 60., i as f32 / 60.)
        }
        assert!(l.angle.abs() < 0.002, "{}", l.angle);
    }

    #[test]
    fn a_held_button_fills_and_runs_empty() {
        let level = |down, from, ms| {
            let at = Instant::now()
                .checked_sub(Duration::from_millis(ms))
                .unwrap();
            Held { down, from, at }.level()
        };
        assert!((level(true, 0., 400) - 0.5).abs() < 0.1);
        assert_eq!(level(true, 0., 900), 1.);
        assert_eq!(level(false, 1., 300), 0.);
    }

    #[test]
    fn the_knob_stretches_on_the_way_and_can_turn_back() {
        let mut k = Knob::resting(false);
        let mut widest = 0f32;
        for _ in 0..6 {
            k.step(true, 1. / 60.);
            widest = widest.max(k.right[0] - k.left[0]);
        }
        assert!((0.3..0.6).contains(&widest), "{widest}");
        let before = k.left[0];
        k.step(false, 1. / 240.);
        assert!((k.left[0] - before).abs() < 0.1);
        for _ in 0..60 {
            k.step(false, 1. / 60.);
        }
        assert!(k.rests(false));
    }

    #[test]
    fn the_fill_stays_inside_the_corners() {
        for level in [0.05, 0.5, 1.] {
            for [x, y] in part([100., 40.], 12., level) {
                assert!((0. ..=100. * level + 0.01).contains(&x) && (0. ..=40.).contains(&y));
                if x == 0. {
                    assert!((12. ..=28.).contains(&y))
                }
            }
        }
    }

    #[test]
    fn only_a_change_in_view_moves() {
        assert!(since("flair-test", false).is_none());
        assert!(since("flair-test", true).is_some());
        assert!(since("flair-other", true).is_none());
    }
}
