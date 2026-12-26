//! Water that is poured in, splashes, and comes to rest.
use super::*;
use shapes::{Point, Sketch, oval};
use std::f32::consts::PI;

/// How long it moves after a touch.
const SECS: f32 = 2.4;
/// How long soda fizzes.
const FIZZ: f32 = 4.;
/// When the poured water arrives, and for how long it runs.
const LANDS: f32 = 0.2;
const RUNS: f32 = 0.5;
/// Where it lands, from -1 at the left to 1 at the right. Beside the middle, so that the
/// water also swings from side to side.
pub const AT: f32 = 0.3;

/// Where a stream runs, and how large its drops are.
pub struct Pour {
    pub top: f32,
    pub floor: f32,
    pub size: f32,
}

/// How long a drink moves after a touch.
pub fn secs(drink: u8) -> f32 {
    if drink == drinks::SODA { FIZZ } else { SECS }
}

pub struct Fluid {
    /// Seconds since each touch, and how many glasses it added.
    touches: Vec<[f32; 2]>,
}

impl Fluid {
    pub fn new(s: &Deck, id: u64) -> Self {
        Self {
            touches: s.rolls.touches(id),
        }
    }

    pub fn rests(&self) -> bool {
        self.touches.is_empty()
    }

    /// How many glasses there are now, on the way to `glasses`.
    pub fn level(&self, glasses: u8) -> f32 {
        let missing: f32 = self
            .touches
            .iter()
            .map(|&[t, by]| {
                let done = if by > 0. {
                    ((t - LANDS) / RUNS).clamp(0., 1.)
                } else {
                    1. - (1. - t / 0.6).clamp(0., 1.).powi(2)
                };
                by * (1. - done)
            })
            .sum();
        (glasses as f32 - missing).max(0.)
    }

    /// How far the surface is above its rest at `x`, from -1 to 1, in parts of a full wave.
    /// The waves of all touches add up, as they do in water.
    fn wave(&self, x: f32, late: f32) -> f32 {
        // How strong each wave is that fits between the walls. More of them, shorter ones.
        const WAVES: [f32; 5] = [1.2, 0.7, 0.5, 0.35, 0.2];
        let mut sum = 0.;
        for &[t, by] in &self.touches {
            let t = t - late - if by > 0. { LANDS } else { 0. };
            if t <= 0. || t >= SECS - LANDS {
                continue;
            }
            // Somebody who drinks only tips the glass.
            let count = if by > 0. { WAVES.len() } else { 1 };
            for (i, strength) in WAVES.iter().enumerate().take(count) {
                let n = (i + 1) as f32;
                let along = |x: f32| (n * PI * (x + 1.) / 2.).cos();
                // Short waves swing faster and die sooner.
                let swing = (9. * n.sqrt() * t).sin() * (-(1.3 + 0.6 * n) * t).exp();
                let push = if by > 0. { -along(AT) } else { 0.7 };
                sum += strength * push * swing * along(x) * (1. - t / (SECS - LANDS))
            }
        }
        sum.clamp(-1.5, 1.5)
    }

    /// The surface between two walls, at rest at `y`. A `late` one belongs to the far side.
    pub fn surface(&self, [from, to]: Point, y: f32, size: f32, late: f32) -> Vec<Point> {
        const STEPS: usize = 48;
        (0..=STEPS)
            .map(|i| {
                let part = i as f32 / STEPS as f32;
                let up = self.wave(part * 2. - 1., late) * size;
                [from + (to - from) * part, y - up]
            })
            .collect()
    }

    /// The stream, what splashes up, and the bubbles it takes down with it.
    pub fn pour(&self, sketch: &mut Sketch, p: &Pour, [from, to]: Point, y: f32, c: Color) {
        let x = from + (to - from) * (AT + 1.) / 2.;
        for &[t, _] in self.touches.iter().filter(|v| v[1] > 0.) {
            stream(sketch, p, [x, y], t, c);
            for i in 0..7 {
                splash(sketch, p, [x, y], t, i, c);
                bubble(sketch, p, [x, y], t, i, c)
            }
        }
    }

    /// The bubbles of soda. They hang in the glass at rest. A touch sends all of them up a few
    /// times, slower and slower, until each is back at its place.
    pub fn fizz(
        &self,
        sketch: &mut Sketch,
        p: &Pour,
        y: f32,
        walls: impl Fn(f32) -> Point,
        c: Color,
    ) {
        let deep = p.floor - y;
        let count = (deep / p.size * 0.16) as usize;
        for i in 0..count {
            let trips = (2 + i % 3) as f32;
            let gone: f32 = self
                .touches
                .iter()
                .map(|[t, _]| 1. - (1. - t / FIZZ).clamp(0., 1.).powf(2.5))
                .sum();
            let up = (mixed(i) + trips * gone).fract();
            // They grow while they rise.
            let r = (1.2 + 1.6 * mixed(i * 3 + 1)) * (0.6 + 0.6 * up) * p.size;
            let at = p.floor - r - up * (deep - 2. * r);
            let [from, to] = walls(at).map(|x| x.round());
            let room = to - from - 6. * r;
            if room <= 0. {
                continue;
            }
            let sway = (gone * trips * 40. + i as f32).sin() * 2. * p.size;
            let x = from + 3. * r + room * mixed(i * i + 2) + sway * (up * PI).sin();
            sketch.fill(&oval([x, at], [r; 2]), c.alpha(0.7))
        }
    }

    /// The head of fresh soda, which falls together, and what sprays out of it.
    pub fn foam(&self, sketch: &mut Sketch, p: &Pour, line: &[Point], c: Color) {
        let (Some(first), Some(last)) = (line.first(), line.last()) else {
            return;
        };
        let head: f32 = self
            .touches
            .iter()
            .filter(|[t, by]| *by > 0. && *t > LANDS && *t < FIZZ)
            .map(|[t, _]| {
                let t = t - LANDS;
                (t / 0.4).min(1.) * (-0.8 * t).exp() * (1. - t / (FIZZ - LANDS))
            })
            .sum();
        let size = head.min(1.) * p.size;
        let width = last[0] - first[0];
        if size < 0.02 || width < 20. * size {
            return;
        }
        let count = (width / (9. * p.size)) as usize;
        for i in 0..2 * count {
            let row = (i / count) as f32;
            let r = size * (5. + 4. * mixed(i));
            let part = ((i % count) as f32 + 0.5 + 0.5 * row) / count as f32;
            let x = (first[0] + width * part).clamp(first[0] + r, last[0] - r);
            let along = (part.min(1.) * (line.len() - 1) as f32) as usize;
            let y = (line[along][1] - r * 0.5 - row * size * 6.).max(p.top + r);
            sketch.fill(&oval([x, y], [r; 2]), c)
        }
        for [t, _] in self.touches.iter().filter(|v| v[1] > 0.) {
            for i in 0..16 {
                let t = t - LANDS - 0.1 - i as f32 * 0.13;
                let up = (120. + 130. * mixed(i)) * t - 420. * t * t;
                if t <= 0. || up <= 0. {
                    continue;
                }
                let x = first[0] + width * (0.1 + 0.8 * mixed(i * 5 + 1));
                let y = line[line.len() / 2][1] - (up + 8.) * p.size;
                sketch.fill(&oval([x, y.max(p.top + 2.)], [1.7 * p.size; 2]), c)
            }
        }
    }
}

fn stream(sketch: &mut Sketch, p: &Pour, [x, y]: Point, t: f32, c: Color) {
    let fallen = |t: f32| (t / LANDS).clamp(0., 1.).powf(1.6);
    let [end, start] = [t, t - RUNS].map(|t| p.top + (y - p.top) * fallen(t));
    if end - start < p.size {
        return;
    }
    const STEPS: usize = 12;
    let side = |sign: f32| {
        (0..=STEPS).map(move |i| {
            let y = start + (end - start) * i as f32 / STEPS as f32;
            // The faster water falls, the thinner it gets.
            let half = 6. * p.size / (1. + (y - p.top) / (70. * p.size)).sqrt();
            let sway = (y / (17. * p.size) - t * 24.).sin() * 0.9 * p.size;
            [x + sign * half + sway, y]
        })
    };
    let stream: Vec<_> = side(1.).chain(side(-1.).rev()).collect();
    sketch.fill(&stream, c)
}

/// A number from 0 to 1 that looks like chance, but is the same in each picture.
fn mixed(i: usize) -> f32 {
    (i as f32 * 0.618 + 0.21).fract()
}

/// Drops that fly up and fall back into the water.
fn splash(sketch: &mut Sketch, p: &Pour, [x, y]: Point, t: f32, i: usize, c: Color) {
    let t = t - LANDS - i as f32 * RUNS / 7.;
    let up = (230. + 110. * mixed(i)) * t - 550. * t * t;
    if t <= 0. || up <= 0. {
        return;
    }
    let side = if i.is_multiple_of(2) { 1. } else { -1. };
    let x = x + side * (35. + 70. * mixed(i + 3)) * t * p.size;
    let r = (2.2 + 2. * mixed(i + 5)) * p.size;
    let y = (y - up * p.size).max(p.top + r);
    sketch.fill(&oval([x, y], [r; 2]), c)
}

fn bubble(sketch: &mut Sketch, p: &Pour, [x, y]: Point, t: f32, i: usize, c: Color) {
    let t = t - LANDS - 0.05 - i as f32 * RUNS / 7.;
    let r = (2. + 2.5 * mixed(i + 1)) * p.size;
    let deep = (y + (45. + 60. * mixed(i)) * p.size).min(p.floor - 2. * r);
    let at = deep - 90. * p.size * t;
    if t <= 0. || at - r <= y {
        return;
    }
    let x = x + ((mixed(i + 2) - 0.5) * 44. + (t * 14. + i as f32).sin() * 3.) * p.size;
    sketch.fill(&oval([x, at], [r; 2]), c.alpha(0.55))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fluid(touches: &[[f32; 2]]) -> Fluid {
        Fluid {
            touches: touches.to_vec(),
        }
    }

    #[test]
    fn the_level_glides_to_the_new_number() {
        for by in [1., -1.] {
            let level = |t: f32| fluid(&[[t, by]]).level(5);
            assert_eq!(level(0.), 5. - by);
            assert_eq!(level(1.), 5.);
        }
        // Two quick touches begin where the first one was.
        assert_eq!(fluid(&[[0.45, 1.], [0., 1.]]).level(5), 3.5);
    }

    #[test]
    fn waves_move_water_but_do_not_make_it() {
        for by in [1., -1.] {
            let line = fluid(&[[0.5, by]]).surface([0., 100.], 0., 10., 0.);
            assert!(line.iter().any(|p| p[1].abs() > 0.5));
            let ends = f32::midpoint(line[0][1], line[line.len() - 1][1]);
            let sum: f32 = line.iter().map(|p| p[1]).sum::<f32>() - ends;
            assert!(sum.abs() / (line.len() as f32) < 0.05, "{sum}");
        }
    }

    #[test]
    fn a_drink_moves_as_long_as_it_shows() {
        // At the end every bubble has made whole trips, so that nothing jumps.
        let gone = 1. - (1. - secs(drinks::SODA) / FIZZ).powf(2.5);
        assert_eq!(gone, 1.);
        assert!(secs(drinks::SODA) >= SECS && secs(drinks::WINE) >= SECS);
    }

    #[test]
    fn water_comes_to_rest() {
        for touches in [vec![], vec![[SECS, 1.]], vec![[SECS, -1.]]] {
            let line = fluid(&touches).surface([0., 100.], 7., 10., 0.);
            assert!(line.iter().all(|p| p[1] == 7.));
        }
    }
}
