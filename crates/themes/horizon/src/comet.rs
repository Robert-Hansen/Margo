//! A comet that crosses the night sky now and then.
use margo_themes_base::prelude::*;

/// Seconds from one comet to the next, and how long one takes to cross.
const EVERY: f64 = 140.;
const CROSSING: f64 = 18.;

/// Which comet is in the sky at the moment `t`, and how far it is, from 0 to 1.
fn flight(t: f64) -> Option<(u32, f32)> {
    let n = (t / EVERY) as u32;
    // Not on the minute, and never at moment 0, where a display at rest stands still.
    let start = 20. + (EVERY - CROSSING - 20.) * motion::chance(n * 5 + 3) as f64;
    let part = (t % EVERY - start) / CROSSING;
    (0. ..1.).contains(&part).then_some((n, part as f32))
}

/// How far a point is from the nearest widget. 0 on a widget.
fn free([x, y]: [f32; 2], [w, h]: [f32; 2], areas: &[[f32; 4]]) -> f32 {
    let (cw, ch) = (w / 48., h / 12.);
    let far = areas.iter().map(|[ax, ay, aw, ah]| {
        let dx = (ax * cw - x).max(x - (ax + aw) * cw).max(0.);
        let dy = (ay * ch - y).max(y - (ay + ah) * ch).max(0.);
        dx.hypot(dy)
    });
    far.fold(f32::MAX, f32::min)
}

/// `sky` is how high the sky is, `size` what the size of the moon follows.
pub fn comet(
    mut shape: Shape,
    [w, h]: [f32; 2],
    sky: f32,
    size: f32,
    areas: &[[f32; 4]],
    t: f64,
) -> Shape {
    let Some((n, part)) = flight(t) else {
        return shape;
    };
    let own = |k: u32| motion::chance(n * 5 + k);
    let long = size * 0.5;
    let way = if own(0) < 0.5 { 1. } else { -1. };
    let from = if way > 0. { -0.05 * w } else { 1.05 * w };
    // The tail has left too before it ends.
    let across = 1.1 * w + long;
    let (top, fall) = (sky * (0.08 + 0.2 * own(1)), sky * (0.12 + 0.22 * own(2)));
    let (x, y) = (from + way * across * part, top + fall * part * part);
    let slope = (2. * fall * part).atan2(across);
    let (sin, cos) = slope.sin_cos();
    let at = |back: f32, side: f32| {
        [
            x - way * (back * cos + side * sin),
            y - back * sin + side * cos,
        ]
    };
    // It goes out before it reaches a widget, so it is never behind text.
    let points = (0..=12).map(|k| at(long * 1.1 * k as f32 / 12., 0.));
    let room = points
        .map(|point| free(point, [w, h], areas))
        .fold(f32::MAX, f32::min);
    let light = (room / (size * 0.12)).min(1.);
    if light <= 0. {
        return shape;
    }
    let head = size * 0.0075;
    // A wide pale tail of dust, and a thin blue one that points a little elsewhere.
    for (reach, wide, bend, c, strong) in [
        (0.85, 0.05, 0.06, 0xE8EEFF, 0.03),
        (1.1, 0.016, -0.025, 0x7FB4FF, 0.036),
    ] {
        const STEPS: usize = 40;
        for k in 1..=STEPS {
            // Short drops lie on long ones, so it fades towards the end.
            let far = k as f32 / STEPS as f32;
            let back = long * reach * far * far.sqrt();
            let edge = |step: usize, side: f32| {
                let p = step as f32 / 12.;
                let half = head * 0.9 * (1. - p) + wide * back * (PI * p.powf(0.8)).sin();
                let middle = bend * long * (back * p / long).powi(2);
                at(back * p, middle + side * half)
            };
            let one = (0..=12).map(|step| edge(step, 1.));
            let other = (0..12).rev().map(|step| edge(step, -1.));
            let drop: Vec<_> = one.chain(other).collect();
            shape = shape.fill(drop, hex(c).alpha(strong * light));
        }
    }
    for k in 0..10 {
        let far = head * (4.6 - 0.4 * k as f32);
        shape = dot(shape, x, y, far, hex(0xBFD8FF).alpha(0.05 * light));
    }
    dot(shape, x, y, head, hex(0xFFFFFF).alpha(light))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_comet_is_rare_and_never_there_at_rest() {
        assert!(flight(0.).is_none());
        let seconds = EVERY as u32 * 10;
        let seen = (0..seconds).filter(|&t| flight(t as f64).is_some()).count();
        assert!((170..=190).contains(&seen), "{seen}");
    }

    #[test]
    fn a_widget_leaves_no_room_for_a_comet() {
        let chat = [[24., 0., 24., 6.]];
        let far = |x, y| free([x, y], [2560., 720.], &chat);
        assert_eq!(far(1280., 100.), 0.);
        assert_eq!(far(2000., 300.), 0.);
        assert_eq!(far(1180., 100.), 100.);
        assert_eq!(far(2000., 400.), 40.);
        assert_eq!(free([5., 5.], [2560., 720.], &[]), f32::MAX);
    }
}
