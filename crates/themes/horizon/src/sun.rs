//! The sun: pale at noon, orange when it is low, and always in a soft glow.
use margo_themes_base::prelude::*;

/// How far the glow reaches, in radii of the sun.
pub const REACH: f32 = 3.4;

/// `low` is 0 at noon and 1 when it rises or sets.
pub fn sun(place: [f32; 3], low: f32) -> El {
    // In steps, so that the picture is not painted again all the time.
    let step = (low * 24.).round();
    let low = step / 24.;
    let warm = |noon: u32, evening: u32| {
        let one = |shift: u32| {
            let [a, b] = [noon, evening].map(|c| (c >> shift & 255) as f32);
            ((a + (b - a) * low) as u32) << shift
        };
        one(16) | one(8) | one(0)
    };
    let glow = warm(0xFFEFC0, 0xFF9A4D);
    let edge = warm(0xFFD877, 0xFF8A3D);
    let middle = warm(0xFFFDF2, 0xFFE3A0);
    painted(("sun", step as u32), place, REACH, move |[a, b], fine| {
        let far = a.hypot(b);
        let out = ((far - 1.) / (REACH - 1.)).clamp(0., 1.);
        Dot::default()
            .over(glow, 0.42 * (1. - out).powi(3))
            .over(edge, ease(1. + fine, 1. - fine, far))
            .over(middle, 0.95 * ease(1., 0.35, far))
    })
}
