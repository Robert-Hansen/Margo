//! Thin clouds that drift past the moon. Only its light makes them visible. Each one is painted
//! once, and then only moves and fades.
use margo_themes_base::prelude::*;
use motion::{chance, seconds, travel};

/// How far the light reaches, in radii of the moon.
const LIGHT: f32 = 4.6;
/// The way from where a cloud appears to where it is gone, and how much of it takes a second.
const WAY: f32 = 20.;
const SPEED: f64 = 0.14;
/// Half the size of the picture of a cloud, and of the light around the moon.
const HALF: f32 = 2.5;

/// Where on the way each cloud starts, and how high it is.
const CLOUDS: [[f32; 2]; 2] = [[5., 0.3], [15., -0.35]];

/// Where the cloud is, from the middle of the moon, and how much light it gets.
fn cloud(n: usize, time: f64) -> [f32; 2] {
    let way = (CLOUDS[n][0] as f64 + time * SPEED).rem_euclid(WAY as f64) as f32;
    let x = way - WAY / 2.;
    [x, ease(LIGHT, 0.6, x.abs())]
}

/// Values between 0 and 1 that change softly from place to place.
fn noise(x: f32, y: f32) -> f32 {
    let (left, top) = (x.floor(), y.floor());
    let own = |i: f32, k: f32| chance((left + i + 64. + 512. * (top + k + 64.)) as u32);
    let across = ease(0., 1., x - left);
    let row = |k: f32| own(0., k) * (1. - across) + own(1., k) * across;
    let down = ease(0., 1., y - top);
    row(0.) * (1. - down) + row(1.) * down
}

fn dot(n: usize, a: f32, b: f32) -> Dot {
    let own = 9. * n as f32;
    let (mut thick, mut part, mut size) = (0., 0.5, 1.);
    // Long and flat, as wind draws them out.
    for _ in 0..4 {
        thick += part * noise(1.1 * a * size + own, 3.4 * b * size + own);
        part *= 0.5;
        size *= 2.1;
    }
    let edge = ease(1., 0.15, (a / HALF).hypot(b / 0.8));
    Dot::default().over(0x55648C, 0.75 * edge * ease(0.24, 0.72, thick))
}

/// `full` is how much of the moon is lit.
pub fn clouds(moon: [f32; 3], full: f32) -> El {
    let r = moon[2];
    // In steps, because another key is another cloud.
    let light = 0.35 + 0.65 * (full * 20.).round() / 20.;
    let key = |n: usize| {
        use std::hash::{Hash, Hasher};
        let mut hash = std::hash::DefaultHasher::new();
        ("cloud", n, r.to_bits(), light.to_bits()).hash(&mut hash);
        hash.finish()
    };
    let mut all = el().absolute(0., 0.);
    // Light spreads in a cloud, so the glow grows while one passes.
    let (halo, clock) = travel(key(CLOUDS.len()), move |_| {
        let near = |n| ease(2.4, 0., cloud(n, seconds())[0].abs());
        [0., 0., light * (0..CLOUDS.len()).map(near).sum::<f32>(), 0.]
    });
    let shine = painted(("halo", 0), moon, HALF, |[a, b], _| {
        let far = a.hypot(b);
        let out = ease(HALF, 0.8, far) * ease(0.9, 1.1, far);
        Dot::default().over(0xAFC0EE, 0.2 * out * out)
    });
    all = all.child(shine.live_opacity(&halo.start));
    for (n, [_, up]) in CLOUDS.into_iter().enumerate() {
        let (moves, _) = travel(key(n), move |_| {
            let [x, lit] = cloud(n, seconds());
            [r * x, 0., light * lit, 0.]
        });
        let place = [moon[0], moon[1] + r * up, r];
        let picture = painted(("cloud", n as u32), place, HALF, |[a, b], _| dot(n, a, b));
        all = all.child(picture.live_offset(&moves.place).live_opacity(&moves.start));
    }
    all.child(clock)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clouds_are_dark_where_they_start_again() {
        for step in 0..2000 {
            let time = step as f64 * 0.1;
            for n in 0..CLOUDS.len() {
                let [x, lit] = cloud(n, time);
                let [next, _] = cloud(n, time + 0.1);
                assert!(next > x || lit == 0., "{n} jumps at {time}");
            }
        }
    }
}
