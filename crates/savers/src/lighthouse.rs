//! The beam sweeps over the sea and lights up the time as it passes.
use super::*;

/// Seconds for one turn of the light.
const TURN: f64 = 10.;
const LIGHT: u32 = 0xFFEFC2;
const NIGHT: u32 = 0x03070E;
const IRON: u32 = 0x2A3645;

const HAND: Hand = Hand {
    down: 0.105,
    across: 0.075,
    gap: 0.2,
    wide: 1.06,
    round: false,
};

/// Seconds since the light last passed the direction `way`.
fn since(t: f64, way: f32) -> f32 {
    ((t - f64::from(way / TAU) * TURN).rem_euclid(TURN)) as f32
}

/// How bright something is that the light last passed `age` seconds ago: it comes on just before,
/// and fades for about `slow` seconds.
fn glow(age: f32, slow: f32, soon: f32) -> f32 {
    (-age / slow).exp() + (-(TURN as f32 - age) / soon).exp()
}

/// The part of the tower between two heights, a little wider below.
fn wall(top: f32, low: f32) -> [[f32; 2]; 4] {
    let half = |y: f32| 15. + 0.085 * (y - 20.);
    [
        [-half(top), top],
        [half(top), top],
        [half(low), low],
        [-half(low), low],
    ]
}

pub fn draw(page: Page, now: &str) -> Vec<El> {
    let Page { wide, high, .. } = page;
    let sea = high * 0.594;
    // The lamp. The tower stands on a rock in the sea.
    let lamp = [(wide * 0.205).max(118.), sea - 130.];
    let night = page.soft("lighthouse", [(0., 0x060B16), (1., 0x13253A)], |_, y| {
        y / sea
    });
    let water = page.still(|pen| pen.fill(page.band(sea, high - sea), hex(0x081320)));
    let mut dice = Dice(31);
    let stars: Vec<[f32; 4]> = (0..(wide * sea / 2500.) as usize)
        .map(|_| {
            let (x, y) = (dice.next() * wide, dice.next().powf(1.3) * (sea - 24.));
            [x, y, 0.5 + 0.9 * dice.next(), TAU * dice.next()]
        })
        .collect();
    // Waves that catch the light: place, width, a start of their own, direction and thickness.
    let waves: Vec<[f32; 6]> = (0..420)
        .map(|_| {
            let near = dice.next().powf(1.5);
            let (x, y) = (dice.next() * wide, sea + 4. + near * (high - sea - 8.));
            let long = 6. + 40. * near * (0.5 + dice.next());
            let way = (16. + 330. * near).atan2(x - lamp[0]);
            [x, y, long, TAU * dice.next(), way, 0.8 + 1.6 * near]
        })
        .collect();
    let digits = letters(now, HAND, 122., wide * 0.65);
    let (light, reach) = (hex(LIGHT), wide.max(1150.));
    let life = page.moving(10.1, move |pen, t| {
        for &[x, y, r, own] in &stars {
            let c = 0.28 + 0.22 * spin(t, 0.5, own);
            pen.dot(x, y, r, hex(0xC9D8E8).alpha(c))
        }
        for &[x, y, long, own, way, bold] in &waves {
            let g = glow(since(t, way), 0.75, 0.16);
            let far = (1.25 - (x - lamp[0]).abs() / reach).clamp(0., 1.);
            let calm = 0.1 + 0.05 * spin(t, 0.8, own);
            let c = if g > 0.12 { light } else { hex(0x5F86A6) };
            let half = long * (0.75 + 0.25 * spin(t, 1.1, own)) / 2.;
            let c = c.alpha((calm + 0.85 * g * far).clamp(0., 1.));
            pen.dash([x - half, y], [x + half, y], bold, c)
        }
        // A ship goes by far out.
        let x = wide + 50. - ((t * 4.) % f64::from(wide + 220.)) as f32;
        pen.at([x, sea], 0., [1., 1.], |pen| {
            let c = hex(NIGHT);
            pen.fill([[-24., -4.], [26., -4.], [19., 4.], [-18., 4.]], c);
            pen.fill(quad(2., -14., 13., 11.), c);
            pen.fill(quad(-9., -19., 2., 16.), c);
            pen.dot(-8., -20., 2.2, hex(0xFF9A6B))
        });
        // Each digit glows on after the light has passed it.
        let place = [
            wide * 0.625 + pen.drift(wide * 0.045, 333.),
            sea - 89. + pen.drift(6., 232.),
        ];
        pen.at(place, 0., [1., 1.], |pen| {
            for (i, digit) in digits.iter().enumerate() {
                let g = glow(since(t, -0.5 + 0.12 * i as f32), 3., 0.25).min(1.);
                let c = hex(0x9DB6CC).mix(light, (g * 6.).min(1.));
                pen.area(digit, c.alpha(0.24 + 0.74 * g))
            }
        });
        // The beam looks longer from the side than from the front.
        let (near, side) = ((t / TURN).fract() as f32 * TAU).sin_cos();
        let end = [lamp[0] + side * reach, lamp[1] + near * 120.];
        let half = 26. + 31. * (1. + near);
        let strong = 0.42 * (0.18 + 0.82 * side.abs());
        let cone = [
            [lamp[0], lamp[1] - 5.],
            [end[0], end[1] - half],
            [end[0], end[1] + half],
            [lamp[0], lamp[1] + 5.],
        ];
        let bright = |part: f32| {
            if part < 0.35 {
                strong * (1. - 0.58 * part / 0.35)
            } else {
                strong * 0.42 * (1. - part) / 0.65
            }
        };
        pen.beam(cone, [lamp, end], light, bright)
    });
    let rock = cut(
        "M-202 178Q-142 142 -80 138Q-32 120 38 128Q94 132 130 156Q178 164 208 180Q-2 200 -202 178Z",
    );
    let tower = page.still(|pen| {
        pen.at(lamp, 0., [1., 1.], |pen| {
            pen.area(&rock, hex(NIGHT));
            pen.fill(wall(20., 130.), hex(0x8996A6));
            pen.fill(wall(38., 58.), hex(0x9A3F38));
            pen.fill(wall(78., 100.), hex(0x9A3F38));
            let shade = [[3., 20.], [15., 20.], [24.4, 130.], [6., 130.]];
            pen.fill(shade, hex(NIGHT).alpha(0.45));
            pen.fill(quad(-4., 64., 6., 9.), hex(0xFFD98A));
            pen.fill(quad(-21., 15., 42., 6.), hex(IRON));
            pen.fill(quad(-13., -14., 26., 30.), hex(IRON));
            pen.area(&cut("M-17 -14Q0 -38 17 -14Z"), hex(IRON));
            pen.fill(quad(-1.5, -38., 3., 10.), hex(IRON));
            pen.fill(quad(-9., -11., 18., 24.), light);
            pen.fill(quad(-1., -11., 2., 24.), hex(IRON))
        })
    });
    let flash = page.moving(10.1, move |pen, t| {
        // It dazzles when it points here.
        let near = ((t / TURN).fract() as f32 * TAU).sin().max(0.).powi(10);
        let r = 34. + 150. * near;
        let bright = |part: f32| {
            let (inner, outer) = (0.55 + 0.45 * near, 0.2 + 0.25 * near);
            if part < 0.25 {
                inner + (outer - inner) * part * 4.
            } else {
                outer * ((1. - part) / 0.75).powf(1.3)
            }
        };
        pen.glow(lamp[0], lamp[1], r, light, bright)
    });
    vec![night, water, life, tower, flash]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_light_comes_round() {
        assert!(since(20., 0.) < 0.01);
        assert!((since(25., 0.) - 5.).abs() < 0.01);
        assert!((since(25., PI)).abs() < 0.01 || since(25., PI) > 9.99);
        assert!(glow(0., 3., 0.25) >= 1. && glow(8., 3., 0.25) < 0.1);
    }
}
