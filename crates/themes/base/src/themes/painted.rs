//! Pictures that are worked out once, dot by dot. For what is soft or full of detail and does not
//! move: showing one costs far less than many shapes on top of each other.
use super::*;
use std::sync::Mutex;

/// One dot of a picture, as red, green, blue and how solid it is, from 0 to 1.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Dot(pub [f32; 4]);

impl Dot {
    /// Paints `rgb` over it.
    pub fn over(self, rgb: u32, light: f32) -> Self {
        let light = light.clamp(0., 1.);
        let Self([r, g, b, a]) = self;
        let all = light + a * (1. - light);
        if all <= 0. {
            return self;
        }
        let one = |old: f32, shift: u32| {
            let new = (rgb >> shift & 255) as f32 / 255.;
            (new * light + old * a * (1. - light)) / all
        };
        Self([one(r, 16), one(g, 8), one(b, 0), all])
    }
}

/// 0 at `from`, 1 at `to`, and soft in between. `from` may be the larger one.
pub fn ease(from: f32, to: f32, x: f32) -> f32 {
    let t = ((x - from) / (to - from)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}

/// What a picture is, and how many dots wide.
type Key = (&'static str, u32, usize);

/// The last pictures, because screens are built every second.
static PAINTED: Mutex<Vec<(Key, rune::Pixels)>> = Mutex::new(Vec::new());

/// A square picture around `x`, `y`. `dot` gets a place, where 1 is `r` away from the middle, and
/// the size of a dot. The picture ends at `reach`. `name` and `kind` tell pictures apart.
pub fn painted(
    (name, kind): (&'static str, u32),
    [x, y, r]: [f32; 3],
    reach: f32,
    dot: impl Fn([f32; 2], f32) -> Dot,
) -> El {
    let half = r * reach;
    // Two for each unit, for displays with small dots.
    let n = (half * 4.).clamp(16., 1200.) as usize;
    let key = (name, kind, n);
    let mut all = PAINTED.lock().unwrap();
    let old = all.iter().find(|(k, _)| *k == key).map(|(_, p)| p.clone());
    let pixels = old.unwrap_or_else(|| {
        let step = 2. * reach / n as f32;
        let place = |i: usize| (i as f32 + 0.5) * step - reach;
        let data = (0..n * n)
            .flat_map(|i| dot([place(i % n), place(i / n)], step).0)
            .map(|v| (v * 255. + 0.5) as u8)
            .collect();
        let new = rune::Pixels::from_rgba(n as u32, n as u32, data);
        if all.len() >= 24 {
            all.remove(0);
        }
        all.push((key, new.clone()));
        new
    });
    el().pixels(&pixels)
        .absolute(x - half, y - half)
        .size(2. * half, 2. * half)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dots_mix_as_layers_do() {
        let red = Dot::default().over(0xFF0000, 1.);
        assert_eq!(red.over(0x0000FF, 0.), red);
        assert_eq!(red.over(0x0000FF, 0.5).0, [0.5, 0., 0.5, 1.]);
        // Half of a colour on nothing stays that colour.
        assert_eq!(Dot::default().over(0xFF0000, 0.5).0, [1., 0., 0., 0.5]);
    }
}
