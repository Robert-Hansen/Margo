//! Koi swim over the time, which lies on the bottom of a dark pond.
use super::*;
use std::{cell::RefCell, rc::Rc};

/// The points along the back of a fish.
const BACK: usize = 10;
/// Half the width of the body at each of them.
const GIRTH: [f32; BACK] = [0.5, 0.84, 1., 1., 0.93, 0.8, 0.64, 0.47, 0.31, 0.17];
const DEEP: u32 = 0x020B0E;

/// Length, colour of the body and of the spots, and the spots: where along the back, how far to
/// the side, and how large.
type Kind = (f32, u32, u32, &'static [[f32; 3]]);

const KINDS: [Kind; 6] = [
    (
        172.,
        0xF4EFE4,
        0xE2542B,
        &[[0., 0., 0.8], [3., 0.3, 1.15], [6., -0.2, 0.8]],
    ),
    (150., 0xE8892B, 0xF6B65C, &[[2., 0., 0.6], [5., 0., 0.5]]),
    (
        160.,
        0xF1EBDD,
        0x23282B,
        &[[1., -0.5, 0.6], [4., 0.5, 0.75], [7., 0., 0.6]],
    ),
    (128., 0xD9482A, 0xF4EFE4, &[[1., 0.2, 0.7], [5., -0.4, 0.8]]),
    (118., 0xEFD9A0, 0xF4EFE4, &[[3., 0., 0.7]]),
    (140., 0xF4EFE4, 0xE2542B, &[[0., 0., 0.72]]),
];

const HAND: Hand = Hand {
    down: 0.115,
    across: 0.05,
    gap: 0.17,
    wide: 1.08,
    round: true,
};

/// A way round the pond that a fish follows: points with the same distance between them.
struct Way {
    points: Vec<[f32; 2]>,
    step: f32,
}

impl Way {
    fn new(dice: &mut Dice, wide: f32, high: f32) -> Self {
        let mut wave = |size: f32| {
            let (size, start) = (size * (0.8 + 0.4 * dice.next()), TAU * dice.next());
            move |q: f32| size * (q + start).sin()
        };
        let (a, b, c) = (wave(0.33), wave(0.1), wave(0.06));
        let (d, e, f) = (wave(0.27), wave(0.13), wave(0.06));
        // It goes along the longer side once while it goes twice along the other.
        let at = |k: usize| {
            let q = TAU * k as f32 / 900.;
            let long = 0.5 + a(q) + b(2. * q) + c(3. * q);
            let short = 0.5 + d(2. * q) + e(q) + f(3. * q);
            if wide > high {
                [long * wide, short * high]
            } else {
                [short * wide, long * high]
            }
        };
        let raw: Vec<_> = (0..900).map(at).collect();
        let next = |k: usize| raw[(k + 1) % raw.len()];
        let full: f32 = (0..raw.len()).map(|k| digits::away(raw[k], next(k))).sum();
        let count = (full / 6.).ceil() as usize;
        let step = full / count as f32;
        let mut points = Vec::with_capacity(count);
        let mut gone = 0.;
        for (k, a) in raw.iter().enumerate() {
            let (b, long) = (next(k), digits::away(*a, next(k)));
            while points.len() < count && points.len() as f32 * step < gone + long {
                let p = (points.len() as f32 * step - gone) / long;
                points.push([a[0] + (b[0] - a[0]) * p, a[1] + (b[1] - a[1]) * p])
            }
            gone += long
        }
        Self { points, step }
    }

    /// How far it turns within the length of a fish, at its sharpest place.
    fn sharpest(&self, size: f32) -> f32 {
        let n = self.points.len();
        let near = ((size * 0.5 / self.step) as usize).max(1);
        let angle = |k: usize| {
            let (a, b) = (self.points[k % n], self.points[(k + 2) % n]);
            (b[1] - a[1]).atan2(b[0] - a[0])
        };
        let turn = |k: usize| {
            let d = angle(k + near) - angle(k);
            (d.sin().atan2(d.cos())).abs()
        };
        (0..n).map(turn).fold(0., f32::max)
    }

    fn at(&self, gone: f64) -> [f32; 2] {
        let n = self.points.len();
        let k = (gone / f64::from(self.step)).rem_euclid(n as f64);
        let (i, p) = (k as usize % n, k.fract() as f32);
        let (a, b) = (self.points[i], self.points[(i + 1) % n]);
        [a[0] + (b[0] - a[0]) * p, a[1] + (b[1] - a[1]) * p]
    }
}

/// The ways of all fish. They are looked for once, as this takes a moment.
fn ways(wide: f32, high: f32) -> Rc<Vec<Way>> {
    thread_local! {
        static KEPT: RefCell<Vec<([f32; 2], Rc<Vec<Way>>)>> = const { RefCell::new(Vec::new()) };
    }
    KEPT.with_borrow_mut(|kept| {
        if let Some((_, ways)) = kept.iter().find(|(size, _)| *size == [wide, high]) {
            return ways.clone();
        }
        let mut dice = Dice(77);
        // The one that suits a long body best.
        let mut find = |size: f32| {
            let some = (0..40).map(|_| Way::new(&mut dice, wide, high));
            some.min_by(|a, b| a.sharpest(size).total_cmp(&b.sharpest(size)))
                .expect("a way")
        };
        let ways = Rc::new(KINDS.iter().map(|k| find(k.0)).collect::<Vec<_>>());
        if kept.len() > 3 {
            kept.clear()
        }
        kept.push(([wide, high], ways.clone()));
        ways
    })
}

/// A point of the back: its place, the direction and half the width of the body.
#[derive(Clone, Copy)]
struct Bone {
    at: [f32; 2],
    way: f32,
    half: f32,
}

impl Bone {
    /// A place so far ahead and to the side.
    fn put(self, x: f32, y: f32) -> [f32; 2] {
        let (sin, cos) = self.way.sin_cos();
        [
            self.at[0] + cos * x - sin * y,
            self.at[1] + sin * x + cos * y,
        ]
    }
}

struct Fish {
    size: f32,
    bones: [Bone; BACK],
    body: Vec<[f32; 2]>,
    fins: [Vec<[f32; 2]>; 5],
}

impl Fish {
    fn new(size: f32, way: &Way, number: usize, t: f64) -> Self {
        let own = number as f32 * 1.7;
        let speed = 27. + 2.1 * number as f64;
        let swing = spin(t, 0.4, own);
        let gone = t * speed + f64::from(9. * swing) + 700. * number as f64;
        let beat = t * (2.1 + speed / 26.) + f64::from(own + 0.4 * swing);
        let gap = f64::from(size / BACK as f32);
        let line: [[f32; 2]; BACK] = std::array::from_fn(|k| way.at(gone - gap * k as f64));
        let bones = std::array::from_fn(|k| {
            let (front, back) = (line[k.saturating_sub(1)], line[(k + 1).min(BACK - 1)]);
            let way = (front[1] - back[1]).atan2(front[0] - back[0]);
            let part = k as f32 / 9.;
            let sway = spin(beat, 1., -0.55 * k as f32) * size * 0.045 * part.powf(1.3);
            Bone {
                at: [line[k][0] - way.sin() * sway, line[k][1] + way.cos() * sway],
                way,
                half: GIRTH[k] * size * 0.125,
            }
        });
        let z = size;
        let head: Bone = bones[0];
        let mut body: Vec<_> = bones.iter().rev().map(|b| b.put(0., b.half)).collect();
        body.extend([
            head.put(z * 0.075, head.half * 0.55),
            head.put(z * 0.105, 0.),
            head.put(z * 0.075, -head.half * 0.55),
        ]);
        body.extend(bones.iter().map(|b| b.put(0., -b.half)));
        let flap = spin(beat, 0.5, 0.) * 0.03;
        let fin = |bone: Bone, side: f32, points: [[f32; 2]; 5]| {
            curved(points.map(|[x, y]| bone.put(x * z, y * z * side)))
        };
        let front = [
            [0.05, 0.1],
            [0.02, 0.26 + flap],
            [-0.13, 0.27 + flap],
            [-0.1, 0.16],
            [-0.05, 0.09],
        ];
        let rear = [
            [0.03, 0.05],
            [0., 0.14],
            [-0.09, 0.14],
            [-0.06, 0.08],
            [-0.04, 0.04],
        ];
        let s = spin(beat, 1., -5.6) * 0.09;
        let end: Bone = bones[BACK - 1];
        let mut tail = curved([
            end.put(z * 0.03, 0.),
            end.put(-z * 0.12, z * (0.1 + s)),
            end.put(-z * 0.29, z * (0.1 + s * 1.7)),
            end.put(-z * 0.17, z * s),
            end.put(-z * 0.27, z * (-0.1 + s * 1.7)),
        ]);
        bend(
            &mut tail,
            end.put(-z * 0.12, z * (-0.1 + s)),
            end.put(z * 0.03, 0.),
        );
        Self {
            size,
            bones,
            body: rounded(&rounded(&body)),
            fins: [
                fin(bones[2], 1., front),
                fin(bones[2], -1., front),
                fin(bones[6], 1., rear),
                fin(bones[6], -1., rear),
                tail,
            ],
        }
    }

    /// The place `along` the back, counted in bones, and `side` of half the width beside it.
    fn skin(&self, along: f32, side: f32) -> [f32; 2] {
        if along < 0. {
            let head = self.bones[0];
            let ahead = (-along * self.size / BACK as f32).min(self.size * 0.07);
            let narrow = 1. - 0.42 * ahead / (self.size * 0.07);
            return head.put(ahead, head.half * side * narrow);
        }
        let along = along.min(8.99);
        let (k, p) = (along as usize, along.fract());
        let [a, b] = [self.bones[k], self.bones[k + 1]].map(|b| b.put(0., b.half * side));
        [a[0] + (b[0] - a[0]) * p, a[1] + (b[1] - a[1]) * p]
    }

    fn draw(&self, pen: &mut Pen, &(z, body, spots, places): &Kind) {
        let body = hex(body);
        for fin in &self.fins {
            pen.fill(fin, body.alpha(0.62))
        }
        pen.fill(&self.body, body);
        for &[k, side, large] in places {
            // A spot ends where the body does.
            let spot: Vec<_> = oval(0., 0., large * 1.7, large)
                .into_iter()
                .map(|[x, y]| self.skin(k + x, (side + y).clamp(-0.93, 0.93)))
                .collect();
            pen.fill(spot, hex(spots))
        }
        let back: Vec<_> = self.bones[2..8].iter().map(|b| b.at).collect();
        pen.line(back, z * 0.02, hex(0x06191D).alpha(0.2));
        for side in [-0.78, 0.78] {
            let head = self.bones[0];
            let [x, y] = head.put(z * 0.035, head.half * side);
            pen.dot(x, y, z * 0.014, hex(0x11181A))
        }
    }
}

/// Goes on from the last point along a curve.
fn bend(points: &mut Vec<[f32; 2]>, by: [f32; 2], to: [f32; 2]) {
    let from = points[points.len() - 1];
    points.extend((1..=7u8).map(|k| {
        let p = f32::from(k) / 7.;
        let mix = |i: usize| {
            let q = 1. - p;
            q * q * from[i] + 2. * q * p * by[i] + p * p * to[i]
        };
        [mix(0), mix(1)]
    }))
}

/// From the first point past the second to the third, and past the fourth to the last.
fn curved([a, b, c, d, e]: [[f32; 2]; 5]) -> Vec<[f32; 2]> {
    let mut points = vec![a];
    bend(&mut points, b, c);
    bend(&mut points, d, e);
    points
}

/// The same outline with its corners cut off.
pub fn rounded(points: &[[f32; 2]]) -> Vec<[f32; 2]> {
    let next = points.iter().cycle().skip(1);
    let near =
        |a: &[f32; 2], b: &[f32; 2], p: f32| [a[0] + (b[0] - a[0]) * p, a[1] + (b[1] - a[1]) * p];
    points
        .iter()
        .zip(next)
        .flat_map(|(a, b)| [near(a, b, 0.25), near(a, b, 0.75)])
        .collect()
}

/// A leaf of a water lily: its place from the left or right and the upper or lower edge, how large
/// it is, and where its notch points.
const PADS: [[f32; 4]; 7] = [
    [36., 46., 74., 0.6],
    [128., 8., 46., 2.4],
    [-52., -46., 88., 3.6],
    [-160., -8., 50., 5.],
    [-18., -164., 40., 1.2],
    [18., -22., 44., 5.6],
    [-580., 8., 38., 4.4],
];

fn leaf(r: f32) -> Area {
    let edge = (0..=60u8).map(|k| {
        let a = 0.2 + (TAU - 0.4) * f32::from(k) / 60.;
        [r * a.cos(), r * a.sin()]
    });
    let points: Vec<_> = std::iter::once([0., 0.]).chain(edge).collect();
    Area::new(&Path::new().polygon(points), FillRule::NonZero)
}

/// The petals of a flower, those below first.
fn flower() -> Vec<(Area, Color)> {
    let mut all = Vec::new();
    for (n, long, wide, c, turn) in [
        (9, 40., 12., 0xD9799B, 0.),
        (8, 30., 10., 0xF0A9BF, 0.3),
        (6, 19., 8., 0xFBDDE5, 0.1),
    ] {
        let petal = cut(&format!(
            "M0 0Q{0} -{wide} {long} 0Q{0} {wide} 0 0Z",
            long / 2.
        ));
        for k in 0..n {
            let turn = turn + TAU * k as f32 / n as f32;
            all.push((petal.rotated(turn, [0., 0.]), hex(c)))
        }
    }
    all
}

pub fn draw(page: Page, now: &str) -> Vec<El> {
    let Page { wide, high, .. } = page;
    let long = wide.max(high) * 0.6;
    let depths = [(0.08, 0x1A4A45), (0.55, 0x0F3134), (1., 0x071A20)];
    let water = page.soft("koi", depths, |x, y| {
        (x - wide * 0.49).hypot(y - high * 0.45) / long
    });
    let stones = page.still(|pen| {
        let mut dice = Dice(77);
        for _ in 0..(wide * high / 5000.) as usize {
            let (x, y) = (dice.next() * wide, dice.next() * high);
            let (size, turn, light) = (5. + 17. * dice.next(), TAU * dice.next(), dice.next());
            let c = hex(if light > 0.5 { 0x2E655C } else { 0x06191D });
            pen.at([x, y], turn, [1., 1.], |pen| {
                pen.fill(oval(0., 0., size, size * 0.68), c.alpha(0.16 + 0.1 * light))
            })
        }
    });
    let ways = ways(wide, high);
    let time = time(now, HAND, 178., wide * 0.84);
    let pads = PADS.map(|[x, y, r, turn]| {
        let x = if x < 0. { wide + x } else { x };
        let y = if y < 0. { high + y } else { y };
        ([x, y], r, turn, leaf(r))
    });
    let flower = flower();
    let life = page.moving(14., move |pen, t| {
        let place = [
            wide / 2. + pen.drift(wide * 0.036, 258.),
            high * 0.51 + pen.drift(high * 0.034, 182.),
        ];
        pen.at(place, 0., [1., 1.], |pen| {
            pen.area(&time, hex(0x9CC9B8).alpha(0.66))
        });
        let fish: Vec<_> = KINDS
            .iter()
            .zip(ways.iter())
            .enumerate()
            .map(|(i, (kind, way))| Fish::new(kind.0, way, i, t))
            .collect();
        pen.at([15., 21.], 0., [1., 1.], |pen| {
            for f in &fish {
                pen.fill(&f.body, hex(DEEP).alpha(0.34));
                for fin in &f.fins {
                    pen.fill(fin, hex(DEEP).alpha(0.34))
                }
            }
        });
        for (f, kind) in fish.iter().zip(&KINDS) {
            f.draw(pen, kind)
        }
        // Now and then something falls into the water.
        for back in 0..3u32 {
            let turn = t / 2.9;
            let n = turn as u32 + 3 - back;
            let age = ((turn.fract() + f64::from(back)) * 2.9) as f32;
            let [x, y] = [motion::chance(2 * n), motion::chance(2 * n + 1)];
            for lag in [0., 0.5, 1.] {
                let age = age - lag;
                if (0. ..5.).contains(&age) {
                    let c = 0.42 * (1. - age / 5.).powi(2) * (1. - 0.4 * lag);
                    let (x, y) = (wide * (0.07 + 0.86 * x), high * (0.1 + 0.8 * y));
                    pen.ring(x, y, 3. + 30. * age, 1.6, hex(0xD5F0E4).alpha(c))
                }
            }
        }
        for (i, ([x, y], r, turn, leaf)) in pads.iter().enumerate() {
            let own = i as f32;
            let sway = spin(t, 0.22, 2. * own);
            let turn = turn + 0.05 * sway;
            let (x, y) = (x + 3. * sway, y + 2. * spin(t, 0.19, own));
            pen.at([x + 9., y + 13.], turn, [1., 1.], |pen| {
                pen.area(leaf, hex(DEEP).alpha(0.36))
            });
            pen.at([x, y], turn, [1., 1.], |pen| {
                pen.area(leaf, hex(if i % 3 == 1 { 0x5E9A55 } else { 0x3F7F4C }));
                for k in 1..9u8 {
                    let a = 0.22 + f32::from(k) * (TAU - 0.44) / 9.;
                    let end = [r * 0.86 * a.cos(), r * 0.86 * a.sin()];
                    pen.dash([0., 0.], end, 1.5, hex(0x8FC07A).alpha(0.5))
                }
                if i == 2 {
                    pen.at([26., 14.], 0., [1., 1.], |pen| {
                        for (petal, c) in &flower {
                            pen.area(petal, *c)
                        }
                        pen.dot(0., 0., 6., hex(0xF2C14E))
                    })
                }
            })
        }
    });
    vec![water, stones, life]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fish_swim_on_evenly_and_stay_in_the_pond() {
        for (wide, high) in [(1280., 360.), (640., 2275.)] {
            for (i, way) in ways(wide, high).iter().enumerate() {
                let full = way.step * way.points.len() as f32;
                for k in 0..400u16 {
                    let gone = f64::from(k) / 400. * f64::from(full);
                    let ([x, y], next) = (way.at(gone), way.at(gone + 10.));
                    let step = digits::away([x, y], next);
                    assert!((8. ..10.1).contains(&step), "{i}: {step}");
                    assert!(x > -90. && x < wide + 90. && y > -90. && y < high + 90.);
                }
            }
        }
    }
}
