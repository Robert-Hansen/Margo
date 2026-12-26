//! Coins in four styles.
use super::*;
use fall::Hops;

/// How long a flip takes.
const SECS: f32 = 1.5;
const HOPS: Hops = Hops {
    first: 0.78,
    spring: 0.32,
    count: 3,
};

// The styles, in the order of their names. The first is the coin with a sun and a moon.
const METALS: u8 = 1;
const HISTORY: u8 = 2;
const TILE: u8 = 3;

/// How many flips a coin remembers.
const KEPT: usize = 10;

/// The last flips, the newest at the end. They are saved in one number: a one, and then a
/// digit for each flip.
fn past(number: i32) -> Vec<bool> {
    let count = number.max(1).ilog2().min(KEPT as u32);
    (0..count).rev().map(|i| number >> i & 1 == 1).collect()
}

fn flipped(number: i32, heads: bool) -> i32 {
    let all = number.max(1) << 1 | i32::from(heads);
    let full = 1 << KEPT;
    if all < full * 2 {
        all
    } else {
        full | all & (full - 1)
    }
}

/// A real coin turns evenly in the air, hops, and rattles around its rim until it lies flat.
struct Flight {
    lift: f32,
    /// How much of its width it shows as height, and how much of its edge.
    open: f32,
    edge: f32,
    /// How far it leans to the side.
    lean: f32,
    /// The side that looks at us, which changes on the way.
    heads: bool,
}

impl Flight {
    fn new(t: f32, heads: bool) -> Self {
        // How far we look at it from the side.
        const VIEW: f32 = 0.36;
        const HIGH: f32 = 88.;
        let (high, _) = HOPS.at(t);
        let air = (t / HOPS.first).min(1.);
        // It lands on its rim, and the rattle takes over from there.
        let [side, front] = if air < 1. {
            [0., fall::rattle(0.)[1] * air]
        } else {
            fall::rattle(((t - HOPS.first) / (SECS - HOPS.first)).min(1.))
        };
        let turn = VIEW + 3. * TAU * air + front;
        let (edge, open) = turn.sin_cos();
        Self {
            lift: high * HIGH,
            open: open.abs(),
            edge: edge.abs(),
            lean: side * 0.5,
            heads: heads == (open >= 0.),
        }
    }
}

/// A coin of `metal` that lies at `centre`.
struct Disc {
    centre: Point,
    r: f32,
    open: f32,
    lean: f32,
    metal: Color,
}

impl Disc {
    /// Starts with the ridged edge.
    fn new(sketch: &mut Sketch, [x, y]: Point, r: f32, f: &Flight, metal: Color) -> Self {
        const RIDGES: usize = 44;
        let y = y - f.lift * r / 118.;
        let deep = r * (0.06 + 0.17 * f.edge);
        let below = |i: usize| {
            let (sin, cos) = (PI * i as f32 / RIDGES as f32).sin_cos();
            leaned([x, y], [r * cos, r * f.open * sin], f.lean)
        };
        let mut wall: Vec<_> = (0..=RIDGES).map(below).collect();
        wall.extend((0..=RIDGES).rev().map(|i| {
            let [x, y] = below(i);
            [x, y + deep]
        }));
        sketch.fill(&wall, darker(metal, 0.45));
        for i in 1..RIDGES {
            let [x, y] = below(i);
            sketch.line(&[[x, y], [x, y + deep]], 1.6, darker(metal, 0.62))
        }
        let disc = Self {
            centre: [x, y],
            r,
            open: f.open,
            lean: f.lean,
            metal,
        };
        disc.round(sketch, 1., lighter(metal, 0.38));
        disc.round(sketch, 0.955, metal);
        disc
    }

    /// A point on the coin, where 1 is the rim.
    fn put(&self, [x, y]: Point) -> Point {
        let from_middle = [x * self.r, y * self.r * self.open];
        leaned(self.centre, from_middle, self.lean)
    }

    fn round(&self, sketch: &mut Sketch, r: f32, c: Color) {
        self.fill(sketch, &oval([0., 0.], [r; 2]), c)
    }

    fn fill(&self, sketch: &mut Sketch, points: &[Point], c: Color) {
        let points: Vec<_> = points.iter().map(|&p| self.put(p)).collect();
        sketch.fill(&points, c)
    }

    /// An inner part that lies a little deeper.
    fn dip(&self, sketch: &mut Sketch, r: f32, c: Color, shadow: Color) {
        self.round(sketch, r + 0.025, shadow);
        self.fill(sketch, &oval([0., 0.025], [r; 2]), c)
    }

    fn minted(&self, sketch: &mut Sketch, heads: bool) {
        const BEADS: usize = 40;
        let low = darker(self.metal, 0.25);
        for i in 0..BEADS {
            let (sin, cos) = (TAU * i as f32 / BEADS as f32).sin_cos();
            self.fill(sketch, &oval([0.865 * cos, 0.865 * sin], [0.026; 2]), low)
        }
        let field = lighter(self.metal, 0.14);
        self.dip(sketch, 0.75, field, low);
        if heads {
            self.sun(sketch, pen(field))
        } else {
            self.moon(sketch, pen(field))
        }
    }

    fn sun(&self, sketch: &mut Sketch, c: Color) {
        for i in 0..12 {
            let a = TAU * i as f32 / 12. - PI / 2.;
            let at = |a: f32, r: f32| [r * a.cos(), r * a.sin()];
            let far = if i % 2 == 0 { 0.62 } else { 0.5 };
            let ray = [at(a - 0.15, 0.36), at(a, far), at(a + 0.15, 0.36)];
            self.fill(sketch, &ray, c)
        }
        self.round(sketch, 0.28, c)
    }

    fn moon(&self, sketch: &mut Sketch, c: Color) {
        const STEPS: usize = 40;
        // Along a circle, and back along a second one inside it.
        let outer = |i: usize| {
            let a = (50. + 260. * i as f32 / STEPS as f32).to_radians();
            [0.5 * a.cos() - 0.04, 0.5 * a.sin()]
        };
        let [x, y] = outer(0);
        let (r, from) = ((x - 0.17).hypot(y), y.atan2(x - 0.17));
        let inner = |i: usize| {
            let a = from + (TAU - 2. * from) * i as f32 / STEPS as f32;
            [0.17 + r * a.cos(), r * a.sin()]
        };
        let crescent: Vec<_> = (0..=STEPS)
            .map(outer)
            .chain((0..=STEPS).rev().map(inner))
            .collect();
        self.fill(sketch, &crescent, c);
        for (x, y, r) in [(0.2, -0.12, 0.17), (0.38, 0.2, 0.1)] {
            let star: Vec<_> = (0..8)
                .map(|i| {
                    let (sin, cos) = (TAU * i as f32 / 8.).sin_cos();
                    let r = if i % 2 == 0 { r } else { r * 0.36 };
                    [x + r * cos, y + r * sin]
                })
                .collect();
            self.fill(sketch, &star, c)
        }
    }
}

fn leaned([cx, cy]: Point, [x, y]: Point, lean: f32) -> Point {
    let (sin, cos) = lean.sin_cos();
    [cx + x * cos - y * sin, cy + x * sin + y * cos]
}

/// The metal of the other side.
fn silver(c: Color) -> Color {
    blend(c, Color::srgb(0xDFE6F2), 0.78)
}

fn word(mode: u8, heads: bool) -> &'static str {
    match (mode, heads) {
        (0, true) => t!("dice-heads"),
        (0, false) => t!("dice-tails"),
        (_, true) => t!("dice-yes"),
        (_, false) => t!("dice-no"),
    }
}

pub fn render(s: &Deck, id: u64, look: &Look, w: f32, h: f32) -> El {
    let Look {
        mode,
        face,
        preview,
    } = *look;
    let t = s.rolls.touches(id).last().map_or(SECS, |t| t[0].min(SECS));
    // The result can be seen before the coin lies still.
    let flying = t < HOPS.secs();
    let number = s.sessions.number(id);
    let past = past(number);
    let heads = past.last().copied();
    let caption = if flying {
        t!("dice-flipping")
    } else {
        heads.map_or(t!("dice-tap-to-flip"), |heads| word(mode, heads))
    };
    let flight = Flight::new(t, heads.unwrap_or(true));
    let c = tint(s);
    let below = if preview { 0. } else { 44. };
    let (width, height) = if face == HISTORY {
        (330., 240. + if preview { 44. } else { 72. })
    } else {
        (300., 322.)
    };
    let u = (w / width).min(h / (height + below));
    let body = if face == TILE {
        tile(c, mode, heads, t, w, h, preview)
    } else {
        let drawing = match face {
            METALS => metals(c, mode, &flight, u),
            HISTORY => minted(c, &flight, [165., 142.], 88., [330., 240.], u),
            _ => minted(c, &flight, [150., 190.], 118., [300., 322.], u),
        };
        let mut body = col().center().child(drawing);
        if !preview {
            let caption = fitted(caption, 27. * u, width * u, ink(0.86));
            body = body.child(el().h(below * u).center().child(caption))
        }
        if face == HISTORY {
            body = body.child(dots(c, &past, flying, u));
            if !preview {
                body = body.child(tally(mode, &past, flying, u))
            }
        }
        body
    };
    if preview {
        return body;
    }
    let body = body.label(caption).key(format!("flip-{id}"));
    gesture(body.radius(30. * u), u, move |s| {
        if s.rolls.progress(id) < 1. {
            return;
        }
        let number = flipped(s.sessions.number(id), chance(id, 2) == 1);
        Rolls::start(s, id, SECS, 1.);
        instruments::Sessions::set_number(s, id, number)
    })
}

fn minted(c: Color, f: &Flight, centre: Point, r: f32, [w, h]: Point, u: f32) -> El {
    let mut sketch = Sketch::new(u);
    let metal = if f.heads { c } else { silver(c) };
    Disc::new(&mut sketch, centre, r, f, metal).minted(&mut sketch, f.heads);
    sketch.finish(w, h)
}

fn metals(c: Color, mode: u8, f: &Flight, u: f32) -> El {
    let mut sketch = Sketch::new(u);
    let (mut ring, mut core) = (c, silver(c));
    if !f.heads {
        std::mem::swap(&mut ring, &mut core)
    }
    let disc = Disc::new(&mut sketch, [150., 190.], 118., f, ring);
    for i in 0..24 {
        let (sin, cos) = (TAU * i as f32 / 24.).sin_cos();
        let mark = [0.8, 0.88].map(|r| disc.put([r * cos, r * sin]));
        sketch.line(&mark, 4., darker(ring, 0.45))
    }
    disc.dip(&mut sketch, 0.68, core, darker(core, 0.4));
    let letter: String = word(mode, f.heads).chars().take(1).collect();
    // It cannot be squeezed, so it is only there while the coin lies nearly flat.
    let letter = text(letter)
        .font(studio::font(108. * u, 700.))
        .color(pen(core))
        .opacity(((f.open - 0.6) * 4.).clamp(0., 1.))
        .offset(0., (disc.centre[1] + 3. - 161.) * u);
    el().size(300. * u, 322. * u)
        .center()
        .child(sketch.finish(300., 322.).absolute(0., 0.))
        .child(letter)
}

/// The last flips. The newest stays empty until the coin has landed.
fn dots(c: Color, past: &[bool], flying: bool, u: f32) -> El {
    let mut line = row().h(44. * u).center().gap(9. * u);
    for i in 0..KEPT {
        let known = past
            .get(i)
            .filter(|_| !flying || i + 1 < past.len())
            .copied();
        let dot = el().size(23. * u, 23. * u).radius(11.5 * u);
        line = line.child(match known {
            Some(true) => dot.fill(c),
            Some(false) => dot.border(3. * u, ink(0.9)),
            None => dot.border(2. * u, ink(0.4)),
        })
    }
    line
}

fn tally(mode: u8, past: &[bool], flying: bool, u: f32) -> El {
    let known = &past[..past.len() - usize::from(flying && !past.is_empty())];
    let count = |heads: bool| known.iter().filter(|v| **v == heads).count();
    let words = format!(
        "{} {}  ·  {} {}",
        word(mode, true),
        count(true),
        word(mode, false),
        count(false)
    );
    el().h(28. * u)
        .center()
        .child(fitted(&words, 20. * u, 320. * u, ink(0.72)))
}

/// The angle of a sign on a rod: it loses speed while it turns, catches at the end and
/// swings out like a spring.
fn swing(t: f32) -> f32 {
    const TURNS: f32 = 3. * TAU;
    const CAUGHT: f32 = 0.85;
    const START: f32 = TURNS / (0.625 * CAUGHT);
    const END: f32 = START * 0.25;
    const SPRING: f32 = 20.;
    if t < CAUGHT {
        return START * t - (START - END) * t * t / (2. * CAUGHT);
    }
    let t = t - CAUGHT;
    let calm = 1. - t / (SECS - CAUGHT);
    TURNS + END / SPRING * (SPRING * t).sin() * (-5. * t).exp() * calm
}

/// The whole widget turns over.
fn tile(c: Color, mode: u8, heads: Option<bool>, t: f32, w: f32, h: f32, preview: bool) -> El {
    let (sin, cos) = swing(t).sin_cos();
    let shown = heads.unwrap_or(true) == (cos >= 0.);
    let u = (w / 300.).min(h / 220.);
    let edge = 5. * u;
    // Room for the near side, which looks wider while the tile turns.
    let (half_w, half_h) = (w * 0.47 - edge, h * 0.5 - edge);
    let r = (40. * u).min(half_h);
    let mut corners = Vec::new();
    for (sx, sy, from) in [
        (1., 1., 0.),
        (-1., 1., 90.),
        (-1., -1., 180.),
        (1., -1., 270.),
    ] {
        for i in 0..=8 {
            let a = (from + 90. * i as f32 / 8.).to_radians();
            let x = sx * (half_w - r) + r * a.cos();
            let y = sy * (half_h - r) + r * a.sin();
            let near = 1. / (1. + y / half_h * sin * 0.06);
            corners.push([w / 2. + x * near, h / 2. + y * cos * near])
        }
    }
    let mut sketch = Sketch::new(1.);
    let fill = if shown { c } else { ink(0.3) };
    sketch.fill(&corners, fill);
    sketch.outline(&corners, edge, c);
    let fore = if shown { pen(c) } else { ink(0.98) };
    let name = heads.map_or("?", |_| word(mode, shown));
    let mut words = col()
        .center()
        .opacity(((cos.abs() - 0.7) * 4.).clamp(0., 1.))
        .child(large(name, 88. * u, w * 0.8, fore));
    if !preview && heads.is_none() {
        words = words.child(large(t!("dice-tap-to-flip"), 24. * u, w * 0.8, fore))
    }
    el().size(w, h)
        .center()
        .child(sketch.finish(w, h).absolute(0., 0.))
        .child(words)
}

/// Like `fitted`, but keeps its colour, as it lies on a colour of ours.
fn large(words: &str, size: f32, width: f32, c: Color) -> El {
    let natural = rune_text::measure(words, &[], studio::font(size, 700.), None).0 + 2.;
    let size = size * (width / natural).min(1.);
    text(words.to_owned())
        .font(studio::font(size, 700.))
        .color(c)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn remembers_the_last_ten() {
        let mut number = 0;
        assert!(past(number).is_empty());
        let flips: Vec<_> = (0..13).map(|i| i % 3 == 0).collect();
        for (i, &heads) in flips.iter().enumerate() {
            number = flipped(number, heads);
            let from = (i + 1).saturating_sub(KEPT);
            assert_eq!(past(number), flips[from..=i]);
        }
        // It has to fit among the saved values.
        assert!(number <= 9999);
    }

    #[test]
    fn lands_on_the_result() {
        for heads in [true, false] {
            let landed = Flight::new(SECS, heads);
            assert_eq!(landed.heads, heads);
            assert_eq!([landed.lift, landed.lean], [0.; 2]);
        }
        assert!((swing(SECS) - 3. * TAU).abs() < 0.001);
    }

    #[test]
    fn nothing_jumps_on_the_way() {
        let mut before = (Flight::new(0., true), swing(0.));
        for i in 1..=1500 {
            let t = i as f32 / 1000.;
            let now = (Flight::new(t, true), swing(t));
            assert!((now.0.open - before.0.open).abs() < 0.04, "{t}");
            assert!((now.0.lift - before.0.lift).abs() < 1., "{t}");
            assert!((now.0.lean - before.0.lean).abs() < 0.02, "{t}");
            assert!((now.1 - before.1).abs() < 0.04, "{t}");
            before = now
        }
    }
}
