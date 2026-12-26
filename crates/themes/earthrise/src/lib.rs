//! The Earth over the ground of the Moon.
mod earth;
use margo_themes_base::prelude::*;

pub struct Earthrise;

impl Design for Earthrise {
    fn name(&self) -> &'static str {
        "Earthrise"
    }

    fn sign(&self) -> u32 {
        0x3F82F0
    }

    fn colors(&self) -> [u32; 3] {
        [0x000000, 0xFFFFFF, 0x8FB8FF]
    }

    fn second(&self, scene: Scene) -> Color {
        hex(if scene.fore == hex(0xFFFFFF) {
            0x6FD3A0
        } else {
            0x1F6E4B
        })
    }

    fn fonts(&self) -> &'static [&'static str] {
        &["Century Gothic", "Segoe UI Variable Display"]
    }

    /// The line across the middle is part of the picture.
    fn sample(&self) -> [[i32; 4]; 4] {
        [[0, 0, 16, 6], [0, 6, 30, 6], [32, 0, 16, 6], [33, 6, 15, 6]]
    }

    fn backdrop(&self, base: El, w: f32, h: f32, areas: &[[f32; 4]]) -> El {
        earthrise(base, w, h, areas)
    }

    fn at(&self, mut scene: Scene, _: usize, _: usize, [_, y, ..]: [f32; 4]) -> Scene {
        // On the ground of the Moon.
        if y >= 6. {
            [scene.ground, scene.fore, scene.accent] = [0xD3D5D9, 0x0C0D10, 0x164FBF].map(hex);
        }
        scene
    }

    fn boxed(&self, scene: Scene) -> bool {
        scene.across
    }

    fn card(&self, scene: Scene, base: El, w: f32, h: f32, u: f32) -> El {
        grounded(scene, base, w, h, u)
    }
}

/// The Earth over the edge of the Moon.
fn earthrise(base: El, w: f32, h: f32, areas: &[[f32; 4]]) -> El {
    let place = match spot(areas, 0.59) {
        Some(Spot::Free(x)) => Some([x * w, h * 0.26, h * 0.18]),
        Some(Spot::Seam(x)) => Some([x * w, h * 0.455, h * 0.064]),
        // Upright: between two widgets over the Moon.
        None if h > w => strips(areas)
            .into_iter()
            .filter(|[top, low]| *top > 0. && *low < 6.)
            .max_by(|a, b| (a[1] - a[0]).total_cmp(&(b[1] - b[0])))
            .map(|[top, low]| {
                let r = ((low - top) / 24. * h * 0.86).min(w * 0.16);
                [w * 0.7, (top + low) / 24. * h, r]
            }),
        None => None,
    };
    let planet = place.map(|globe| {
        let [x, y, r] = globe;
        // Only this square is drawn again while the Earth turns.
        let turning = motion::slow_layer(2. * r, 2. * r, move |t, shape| {
            earth::land(shape, [r, r, r], t)
        });
        el().absolute(0., 0.)
            .size(w, h)
            .child(earth::sea(globe))
            .child(turning.absolute(x - r, y - r))
            .child(earth::night(globe))
    });
    let top = |x: f32| {
        let t = x * 2. - 1.;
        h * (0.462 + 0.075 * t * t)
    };
    let mut ground: Vec<[f32; 2]> = (0..=64)
        .map(|k| k as f32 / 64.)
        .map(|x| [x * w, top(x)])
        .collect();
    ground.extend([[w, h], [0., h]]);
    let mut shape = Shape::new().fill(ground, hex(0xD3D5D9));
    // Craters lie on the line between the upper and the lower widgets, seen from the side.
    for (x, down, rx) in [
        (0.07, 0.018, 0.016),
        (0.21, 0.012, 0.03),
        (0.36, 0.008, 0.017),
        (0.5, 0.022, 0.042),
        (0.655, 0.01, 0.02),
        (0.78, 0.018, 0.033),
        (0.93, 0.012, 0.02),
    ] {
        let (x, y) = (x * w, top(x) + (down + 0.012) * h);
        let (rx, ry) = (rx * w, rx * w * 0.13);
        shape = shape
            .fill(oval(x, y + ry * 0.3, rx * 1.06, ry * 1.25), hex(0xE9EAED))
            .fill(oval(x, y, rx, ry), hex(0xBCC0C6));
    }
    base.fill(hex(0))
        .child(stars(w, h, h * 0.54, areas))
        .children(planet)
        .child(layer(shape, w, h))
}
