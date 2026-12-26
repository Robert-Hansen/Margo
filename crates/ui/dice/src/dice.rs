//! Dice in four styles.
use super::*;
use fall::Hops;
use solid::{Face, V, figures, lens, model, rolled};
use std::sync::OnceLock;

pub const SIDES: [i32; 6] = [4, 6, 8, 10, 12, 20];
// Keep the original three mode indices compatible with saved layouts.
pub const MODES: [u8; 6] = [3, 0, 4, 5, 1, 2];

pub fn index(mode: u8) -> usize {
    MODES.iter().position(|m| *m == mode).unwrap_or(1)
}

// The styles, in the order of their names. The first has numbers on the faces.
/// Spots go up to six, so it is always a cube.
pub const PIPS: u8 = 1;
const GLASS: u8 = 2;
const PAIR: u8 = 3;

/// The second die of a pair is saved in the same number.
const SECOND: i32 = 100;

fn faces(sides: i32) -> &'static [Face] {
    static MODELS: OnceLock<[Vec<Face>; 6]> = OnceLock::new();
    let i = SIDES.iter().position(|n| *n == sides).unwrap_or(1);
    &MODELS.get_or_init(|| SIDES.map(model))[i]
}

const HOPS: Hops = Hops {
    first: 0.62,
    spring: 0.48,
    count: 4,
};
/// The second die of a pair is thrown a moment later.
const LATER: f32 = 0.13;
/// How high the first hop goes, for a die with this radius.
const HIGH: f32 = 72.;
const R: f32 = 122.;

/// How far a die is turned to the side. A cube shows three faces.
fn tilt(sides: i32) -> Point {
    if sides == 6 {
        [0.42, 0.38]
    } else {
        [0.1, 0.12]
    }
}

/// A die at one moment of its roll.
struct Die {
    sides: i32,
    value: i32,
    /// How high it is, where the first hop reaches 1.
    high: f32,
    /// Which part of its turning is left.
    left: f32,
    centre: Point,
    r: f32,
    tilt: Point,
    c: Color,
}

impl Die {
    fn faces(&self) -> Vec<Face> {
        rolled(faces(self.sides), self.value, self.left, self.tilt)
    }

    fn view(&self) -> impl Fn(V) -> Point + use<> {
        let [x, y] = self.centre;
        lens([x, y - self.high * HIGH * self.r / R], self.r)
    }

    /// From 0 to 1 while the result comes to rest on top.
    fn landed(&self, f: &Face) -> f32 {
        if f.value == self.value {
            settled(self.left)
        } else {
            0.
        }
    }

    fn shade(&self, f: &Face) -> Color {
        let plain = darker(self.c, 0.5 * (1. - f.light()));
        blend(plain, lighter(self.c, 0.3), self.landed(f))
    }

    /// Lies where the die touches the floor once it is at rest.
    fn shadow(&self, sketch: &mut Sketch) {
        let view = lens(self.centre, self.r);
        let y = rolled(faces(self.sides), self.value, 0., self.tilt)
            .iter()
            .flat_map(|f| &f.corners)
            .map(|&p| view(p)[1])
            .fold(0., f32::max);
        // Higher up it is smaller and paler.
        let width = self.r * 0.8 * (1. - 0.45 * self.high);
        let floor = oval([self.centre[0], y], [width, self.r * 0.085]);
        sketch.fill(&floor, self.c.alpha(0.2 - 0.12 * self.high))
    }

    fn engraved(&self, sketch: &mut Sketch) {
        let view = self.view();
        let on = |points: Vec<V>| points.into_iter().map(&view).collect::<Vec<_>>();
        let size = match self.sides {
            4 => 0.62,
            6 => 0.74,
            8 => 0.5,
            20 => 0.31,
            _ => 0.42,
        };
        for f in self.faces().iter().filter(|f| f.front()) {
            let (fill, top) = (self.shade(f), self.landed(f));
            sketch.soft(&on(f.inset(1.)), 1.5, lighter(fill, 0.32));
            sketch.soft(&on(f.inset(0.93)), 1.5, fill);
            let size = size * (0.9 + 0.32 * top);
            let width = size * self.r * (0.12 + 0.03 * top);
            let ink = pen(fill).alpha(0.55 + 0.45 * top);
            for line in figures(f.value, self.sides) {
                let line = line.into_iter().map(|p| f.at(p.map(|v| v * size)));
                sketch.line(&on(line.collect()), width, ink)
            }
        }
    }

    fn pips(&self, sketch: &mut Sketch) {
        let view = self.view();
        let on = |points: Vec<V>| points.into_iter().map(&view).collect::<Vec<_>>();
        let front: Vec<_> = self.faces().into_iter().filter(Face::front).collect();
        for f in &front {
            sketch.soft(&on(f.inset(0.85)), self.r * 0.09, darker(self.c, 0.5))
        }
        for f in &front {
            let fill = self.shade(f);
            sketch.soft(&on(f.inset(0.8)), self.r * 0.08, fill);
            for &[x, y] in spots(f.value) {
                let spot = oval([x * 0.29, y * 0.29], [0.105; 2]);
                let spot = spot.into_iter().map(|p| f.at(p)).collect();
                sketch.fill(&on(spot), pen(fill))
            }
        }
    }

    fn glass(&self, sketch: &mut Sketch) {
        let view = self.view();
        let faces = self.faces();
        let on = |f: &Face| f.corners.iter().map(|&p| view(p)).collect::<Vec<_>>();
        for f in faces.iter().filter(|f| !f.front()) {
            sketch.outline(&on(f), 2., self.c.alpha(0.5))
        }
        let edge = blend(self.c, ink(1.), 0.45);
        for f in faces.iter().filter(|f| f.front()) {
            let light = (f.light() * 2. - 1.).max(0.);
            sketch.fill(&on(f), self.c.alpha(0.12 + 0.34 * light));
            sketch.outline(&on(f), 3.5, edge)
        }
    }
}

fn settled(left: f32) -> f32 {
    (1. - left / 0.06).max(0.)
}

fn spots(value: i32) -> &'static [Point] {
    // An odd number has one in the middle.
    const SPOTS: [Point; 7] = [
        [0., 0.],
        [-1., 1.],
        [1., -1.],
        [1., 1.],
        [-1., -1.],
        [-1., 0.],
        [1., 0.],
    ];
    let from = usize::from(value % 2 == 0);
    &SPOTS[from..from + value.clamp(1, 6) as usize]
}

pub fn render(s: &Deck, id: u64, look: &Look, w: f32, h: f32) -> El {
    let Look {
        mode,
        face,
        preview,
    } = *look;
    let sides = if face == PIPS { 6 } else { SIDES[index(mode)] };
    let secs = HOPS.secs() + if face == PAIR { LATER } else { 0. };
    let rolling = s.rolls.progress(id) < 1.;
    let t = s.rolls.touches(id).last().map_or(secs, |t| t[0]);
    let number = s.sessions.number(id);
    let (first, second) = (number % SECOND, number / SECOND);
    let pair = face == PAIR;
    let missing = |n: i32| !(1..=sides).contains(&n);
    // Also after the kind of die has changed.
    let new = missing(first) || missing(second) && pair;
    let below = if preview { 0. } else { 44. };
    let (width, height) = if pair { (380., 342.) } else { (320., 340.) };
    let u = (w / width).min(h / (height + below));
    let first = if new { sides } else { first };
    let second = if new { sides } else { second };
    let drawing = if pair {
        both(s, sides, [first, second], t, rolling, u)
    } else {
        single(s, face, sides, first, t, u)
    };
    if preview {
        return drawing;
    }
    let name = if pair {
        format!("2 × D{sides}")
    } else {
        format!("D{sides}")
    };
    let caption = if rolling {
        t!("dice-rolling").to_owned()
    } else if new {
        format!("{name}  ·  {}", t!("dice-tap-to-roll"))
    } else if pair {
        format!("{first} + {second}")
    } else {
        format!("{name}  ·  {first}")
    };
    let caption = fitted(&caption, 27. * u, width * u, ink(0.86));
    let body = col()
        .center()
        .child(drawing)
        .child(el().h(below * u).center().child(caption));
    gesture(body.key(format!("roll-{id}")), u, move |s| {
        if s.rolls.progress(id) < 1. {
            return;
        }
        let roll = || 1 + chance(id, sides as u64);
        let number = roll() + if pair { SECOND * roll() } else { 0 };
        Rolls::start(s, id, secs, 1.);
        instruments::Sessions::set_number(s, id, number)
    })
}

fn single(s: &Deck, face: u8, sides: i32, value: i32, t: f32, u: f32) -> El {
    let (high, left) = HOPS.at(t);
    let die = Die {
        sides,
        value,
        high,
        left,
        centre: [160., 200.],
        r: R,
        tilt: if face == GLASS {
            [0.3, 0.26]
        } else {
            tilt(sides)
        },
        c: tint(s),
    };
    let mut sketch = Sketch::new(u);
    die.shadow(&mut sketch);
    match face {
        PIPS => die.pips(&mut sketch),
        GLASS => die.glass(&mut sketch),
        _ => die.engraved(&mut sketch),
    }
    let mut body = el()
        .size(320. * u, 340. * u)
        .center()
        .child(sketch.finish(320., 340.).absolute(0., 0.));
    if face == GLASS && settled(left) > 0. {
        let number = label(value.to_string(), 96. * u, ink(1.))
            .opacity(settled(left))
            .offset(0., (30. - high * HIGH) * u);
        body = body.child(number)
    }
    body
}

fn both(s: &Deck, sides: i32, values: [i32; 2], t: f32, rolling: bool, u: f32) -> El {
    let c = tint(s);
    let mut sketch = Sketch::new(u);
    let [turn, lean] = tilt(sides);
    let dice = [
        (98., turn, c, t),
        (282., -turn, lighter(c, 0.72), (t - LATER).max(0.)),
    ];
    for ((x, turn, c, t), value) in dice.into_iter().zip(values) {
        let (high, left) = HOPS.at(t);
        let die = Die {
            sides,
            value,
            high,
            left,
            centre: [x, 134.],
            r: 80.,
            tilt: [turn, lean],
            c,
        };
        die.shadow(&mut sketch);
        if sides == 6 {
            die.pips(&mut sketch)
        } else {
            die.engraved(&mut sketch)
        }
    }
    let total = if rolling {
        "–".to_owned()
    } else {
        values.iter().sum::<i32>().to_string()
    };
    let total = label(total, 98. * u, ink(1.));
    col()
        .center()
        .child(sketch.finish(380., 234.))
        .child(el().h(108. * u).center().child(total))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn modes_have_a_place() {
        for (i, mode) in MODES.into_iter().enumerate() {
            assert_eq!(index(mode), i)
        }
    }

    #[test]
    fn as_many_spots_as_the_number() {
        for n in 1..=6 {
            let spots = spots(n);
            assert_eq!(spots.len(), n as usize);
            // They look the same upside down.
            for [x, y] in spots {
                assert!(spots.contains(&[-x, -y]))
            }
        }
    }
}
