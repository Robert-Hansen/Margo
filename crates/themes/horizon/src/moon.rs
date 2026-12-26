//! The moon as it is tonight: dark plains, a few craters with bright rims, and rays around the
//! largest. The part that the sun does not reach is nearly as dark as the sky.
use margo_themes_base::prelude::*;

/// Plains, as the middle, half the width and height, and a number for the outline.
const PLAINS: [[f32; 5]; 10] = [
    [-0.3, -0.42, 0.27, 0.23, 0.4],
    [0.2, -0.37, 0.18, 0.16, 2.1],
    [0.36, -0.1, 0.22, 0.17, 3.3],
    [0.69, -0.29, 0.1, 0.075, 1.2],
    [-0.6, -0.06, 0.2, 0.38, 5.1],
    [-0.36, 0.08, 0.2, 0.14, 0.9],
    [-0.18, 0.34, 0.2, 0.14, 4.2],
    [-0.5, 0.4, 0.11, 0.1, 2.7],
    [0.6, 0.12, 0.12, 0.17, 0.2],
    [0.43, 0.22, 0.09, 0.09, 3.9],
];

const CRATERS: [[f32; 3]; 12] = [
    [-0.1, 0.68, 0.065],
    [-0.3, -0.07, 0.055],
    [-0.53, -0.12, 0.035],
    [0.12, 0.5, 0.05],
    [0.3, 0.62, 0.04],
    [0.16, 0.12, 0.045],
    [0.5, 0.5, 0.05],
    [-0.35, 0.62, 0.04],
    [0.02, 0.86, 0.035],
    [0.66, -0.52, 0.04],
    [-0.12, -0.6, 0.03],
    [0.28, 0.34, 0.03],
];

/// How far the glow reaches, in radii of the moon.
const REACH: f32 = 1.45;

/// How much of the moon is lit at this `phase`, from 0 to 1.
pub fn lit(phase: f32) -> f32 {
    (1. - (TAU * phase).cos()) / 2.
}

/// `phase` goes from one new moon at 0 over the full moon at a half to the next at 1.
pub fn moon(place: [f32; 3], phase: f32) -> El {
    // In steps, so that the picture is only painted again about twice a day.
    const STEPS: f32 = 60.;
    let step = (phase * STEPS).round() % STEPS;
    let phase = step / STEPS;
    painted(("moon", step as u32), place, REACH, move |[a, b], fine| {
        let far = a.hypot(b);
        let out = ((far - 1.) / (REACH - 1.)).clamp(0., 1.);
        // Less of it around the dark side, but all around a full moon.
        let full = lit(phase);
        let side = ease(-1., 1., sunward(a, b, phase)[0] / far.max(0.01));
        let shine = full * (side + (1. - side) * full.powi(3));
        let glow = Dot::default().over(0xBFD0F5, 0.26 * shine * (1. - out).powi(2));
        if far > 1. + fine {
            return glow;
        }
        // Brightest at the top left, and a little darker towards the edge.
        let bright = ease(1.35, 0.1, (a + 0.3).hypot(b + 0.3));
        let mut dot = Dot::default()
            .over(0xC3CCDD, 1.)
            .over(0xF6F8FC, bright)
            .over(0xFFFFFF, 0.35 * rays(a, b));
        for [px, py, wide, high, own] in PLAINS {
            let (x, y) = ((a - px) / wide, (b - py) / high);
            let turn = y.atan2(x);
            let wave = 1. + 0.12 * (3. * turn + own).sin() + 0.07 * (5. * turn + 2. * own).sin();
            dot = dot.over(0x7F8DAA, 0.5 * ease(1.15, 0.8, x.hypot(y) / wave));
        }
        for [px, py, d] in CRATERS {
            // Flatter near the edge, where they are seen from the side.
            let out = px.hypot(py);
            let flat = (1. - out * out).sqrt().max(0.35);
            let (sin, cos) = py.atan2(px).sin_cos();
            // The floor lies a little to the right, so the wall at the top left is in the shade.
            let ring = |size: f32, slide: f32| {
                let (x, y) = (a - px - slide * d, b - py - slide * d);
                let far = ((x * cos + y * sin) / flat).hypot(y * cos - x * sin) / d;
                let soft = 0.6 * fine / d + 0.08;
                ease(size + soft, size - soft, far)
            };
            dot = dot
                .over(0xFFFFFF, 0.55 * ring(1.25, 0.))
                .over(0x8391AE, 0.75 * ring(0.95, 0.))
                .over(0xD5DCE9, 0.8 * ring(0.72, 0.2));
        }
        // Earth sends a little light to the dark side.
        let Dot(moon) = dot.over(0x0B1126, 0.97 * dark(a, b, phase));
        let solid = ease(1. + fine, 1. - fine, far);
        // The glow counts for little, as it is faint. Otherwise its colour draws a line here.
        let behind = glow.0[3] * (1. - solid);
        let all = solid + behind;
        let mix = |i: usize| (moon[i] * solid + glow.0[i] * behind) / all.max(0.001);
        Dot([mix(0), mix(1), mix(2), all])
    })
}

/// Bright dust in lines around the largest crater.
fn rays(a: f32, b: f32) -> f32 {
    let [x, y, _] = CRATERS[0];
    let (far, turn) = ((a - x).hypot(b - y), (b - y).atan2(a - x));
    [0.7, 0.42, 0.85, 0.5, 0.75, 0.3, 0.22, 0.28, 0.45]
        .into_iter()
        .enumerate()
        .map(|(k, long)| {
            let (side, ahead) = (turn + 2.75 - 0.324 * k as f32).sin_cos();
            if ahead < 0. {
                return 0.;
            }
            ease(0.035, 0., far * side.abs()) * ease(long, 0., far)
        })
        .fold(0., f32::max)
}

/// How far a place is towards the sun, and across. The light comes from the right until the full
/// moon, and from the left after it.
fn sunward(a: f32, b: f32, phase: f32) -> [f32; 2] {
    // The moon leans, as it does in the north.
    const LEAN: f32 = 0.35;
    let (sin, cos) = LEAN.sin_cos();
    let (x, y) = (a * cos + b * sin, b * cos - a * sin);
    [if phase < 0.5 { x } else { -x }, y]
}

/// How dark a place on the moon is.
fn dark(a: f32, b: f32, phase: f32) -> f32 {
    let [x, y] = sunward(a, b, phase);
    let side = (x / (1. - y * y).max(0.0001).sqrt()).clamp(-1., 1.);
    let border = (TAU * phase).cos();
    // Softer where the light only grazes the ground. A full moon has no border at all.
    let soft = 0.16 * (1. - border * border).sqrt() + 0.02;
    ease(border + soft, border - soft, side)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_light_moves_from_right_to_left() {
        let left = |phase| dark(-0.8, 0., phase);
        let right = |phase| dark(0.8, 0., phase);
        // New, growing, full and shrinking.
        assert!(left(0.) > 0.9 && right(0.) > 0.9);
        assert!(left(0.25) > 0.9 && right(0.25) < 0.1);
        assert!(left(0.5) < 0.1 && right(0.5) < 0.1);
        assert!(left(0.75) < 0.1 && right(0.75) > 0.9);
        assert!(lit(0.) < 0.01 && lit(0.5) > 0.99);
    }
}
