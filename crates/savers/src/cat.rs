//! A cat sleeps on the windowsill, until a firefly comes too close.
use super::*;

const FUR: u32 = 0xE58E4C;
const DARK: u32 = 0xB9622F;
const PALE: u32 = 0xF8E3C4;
const INK: u32 = 0x3B2018;
const TOWN: u32 = 0x0D1430;

const HAND: Hand = Hand {
    down: 0.2,
    across: 0.18,
    gap: 0.1,
    wide: 1.,
    round: true,
};

/// The middle of the head, seen from where the cat lies.
const HEAD: [f32; 2] = [-118., -57.];

/// Every part of the cat that keeps its form.
struct Cat {
    body: Area,
    stripes: Vec<Area>,
    leg: Area,
    fold: Vec<[f32; 2]>,
    ears: [[Area; 2]; 2],
    head: Area,
    nose: Area,
    mouth: Vec<[f32; 2]>,
}

/// The points along the lines of a path.
fn along(path: &str) -> Vec<[f32; 2]> {
    let parts = Path::from_svg(path).subpaths.into_iter();
    parts.flat_map(|part| part.points).collect()
}

impl Cat {
    fn new() -> Self {
        let back = along("M-124 0C-150 -66 -70 -112 14 -116C112 -120 176 -70 172 -14");
        // The height of the back at a place.
        let top = |x: f32| {
            let near = |p: &&[f32; 2]| ((p[0] - x).abs() * 10.) as u32;
            back.iter().min_by_key(near).map_or(0., |p| p[1])
        };
        // A stripe begins on the back and ends in a point.
        let stripe = |x: f32, long: f32| {
            let (a, b) = (top(x - 7.), top(x + 7.));
            let end = [x + 9., top(x) + long];
            cut(&format!(
                "M{} {a}L{x} {}L{} {b}Q{} {} {} {}Q{} {} {} {a}Z",
                x - 7.,
                top(x),
                x + 7.,
                x + 18.,
                b + long * 0.6,
                end[0],
                end[1],
                x + 4.,
                a + long * 0.6,
                x - 7.,
            ))
        };
        let ear = |s: f32| {
            [
                format!(
                    "M-21 14Q{} -36 {} -37Q{} -34 21 14Z",
                    -7. + s * 4.,
                    s * 5.,
                    11. + s * 4.
                ),
                format!("M-10 8Q-2 -22 {} -23Q8 -18 11 8Z", s * 4.),
            ]
            .map(|path| cut(&path))
        };
        Self {
            body: cut(
                "M-124 0C-150 -66 -70 -112 14 -116C112 -120 176 -70 172 -14C171 -2 164 2 152 2L-112 2Z",
            ),
            stripes: [(-34., 34.), (0., 42.), (34., 46.), (68., 42.), (102., 36.)]
                .map(|(x, long)| stripe(x, long))
                .into(),
            leg: cut("M44 2C30 -56 70 -76 106 -70C150 -62 168 -26 160 2Z"),
            fold: along("M46 -12C40 -54 70 -74 104 -70"),
            ears: [ear(-1.), ear(1.)],
            head: cut(
                "M0 -46C44 -48 68 -22 66 8C64 36 34 47 0 47C-34 47 -64 36 -66 8C-68 -22 -44 -48 0 -46Z",
            ),
            nose: cut("M-7 13Q0 10 7 13Q4 21 0 21Q-4 21 -7 13Z"),
            mouth: along("M-10 28Q-1 29 0 21Q1 29 10 28"),
        }
    }

    /// `eye` is how far its eyes are open, and `look` where they look.
    fn draw(&self, pen: &mut Pen, t: f64, eye: f32, look: f32) {
        let [fur, dark, pale] = [FUR, DARK, PALE].map(hex);
        let breath = spin(t, 1.5, 0.);
        pen.fill(oval(14., 2., 178., 8.), hex(0x5A3428));
        // The tail hangs over the edge of the sill.
        let sway = 13. * spin(t, 0.8, 0.);
        let tail = along(&format!(
            "M138 -20C196 -22 200 8 {} 24Q{} 40 {} 46",
            192. + sway * 0.25,
            186. + sway * 0.6,
            200. + sway
        ));
        pen.line(&tail, 23., fur);
        let count = tail.len();
        for part in 2..5 {
            let k = count * part / 5;
            let (a, b) = (tail[k - 1], tail[(k + 1).min(count - 1)]);
            let long = digits::away(a, b).max(0.1);
            let [x, y] = [(b[0] - a[0]) / long, (b[1] - a[1]) / long];
            // Across the tail.
            let [cx, cy] = tail[k.min(count - 1)];
            let edge =
                |side: f32, on: f32| [cx - y * 11.5 * side + x * on, cy + x * 11.5 * side + y * on];
            pen.fill(
                [edge(1., -4.), edge(1., 4.), edge(-1., 4.), edge(-1., -4.)],
                dark,
            )
        }
        pen.at(
            [0., 0.],
            0.,
            [1. + 0.007 * breath, 1. + 0.022 * breath],
            |pen| {
                pen.area(&self.body, fur);
                for stripe in &self.stripes {
                    pen.area(stripe, dark)
                }
                pen.area(&self.leg, hex(0xEB9A5B));
                pen.line(&self.fold, 3., dark);
                pen.fill(plate(34., -14., 66., 17., 8.5), pale)
            },
        );
        for x in [-176., -118.] {
            pen.fill(plate(x, -16., 62., 20., 10.), pale)
        }
        let place = [HEAD[0], HEAD[1] + 0.9 * breath - 3. * eye];
        pen.at(place, 0., [1., 1.], |pen| self.face(pen, t, eye, look))
    }

    fn face(&self, pen: &mut Pen, t: f64, eye: f32, look: f32) {
        let [fur, dark, pale, ink] = [FUR, DARK, PALE, INK].map(hex);
        // Now and then an ear twitches.
        let twitch = (spin(t, 0.9, 0.) - 0.93).max(0.) * 14. * spin(t, 26., 0.);
        for (i, [outer, inner]) in self.ears.iter().enumerate() {
            let s = if i == 0 { -1. } else { 1. };
            let turn = 0.2 * s + if i == 1 { 0.22 * twitch } else { 0. };
            pen.at([37. * s, -32.], turn, [1., 1.], |pen| {
                pen.area(outer, fur);
                pen.area(inner, hex(0xF2B7A0))
            })
        }
        pen.area(&self.head, fur);
        for (x, long) in [(-15., 15.), (0., 21.), (15., 15.)] {
            pen.dash([x, -39.], [x * 0.8, -39. + long], 7., dark)
        }
        for s in [-1., 1.] {
            pen.dash([59. * s, 4.5], [49. * s, 7.], 5., dark);
            pen.dash([57. * s, 18.], [49. * s, 18.], 5., dark);
            pen.fill(oval(12. * s, 26., 18., 14.), pale)
        }
        pen.area(&self.nose, hex(0xD9705F));
        pen.line(&self.mouth, 2.4, ink);
        for s in [-1., 1.] {
            pen.dash([32. * s, 24.], [82. * s, 17.], 1.8, pale.alpha(0.75));
            pen.dash([32. * s, 29.], [80. * s, 34.], 1.8, pale.alpha(0.75))
        }
        for x in [-29., 29.] {
            let arc = |y: f32, rx: f32, ry: f32, from: f32, to: f32| -> Vec<[f32; 2]> {
                (0..=14u8)
                    .map(|k| {
                        let a = from + (to - from) * f32::from(k) / 14.;
                        [x + rx * a.cos(), y + ry * a.sin()]
                    })
                    .collect()
            };
            if eye < 0.12 {
                pen.line(arc(-4., 13., 13., 0.35, PI - 0.35), 3.4, ink);
                continue;
            }
            let (rx, ry) = (13.5, 13. * eye);
            pen.fill(oval(x, 1., rx, ry), hex(0xE9EE9A));
            let (px, py) = (5. * look.cos(), 4. * look.sin());
            // The lids cover a part of it.
            let within = |[dx, dy]: [f32; 2]| {
                let out = (dx / rx).hypot(dy / ry).max(1.);
                [x + dx / out, 1. + dy / out]
            };
            let pupil: Vec<_> = oval(px, py, 6.4, 9.5).into_iter().map(within).collect();
            pen.fill(pupil, ink);
            if eye > 0.6 {
                pen.dot(x + px - 2., 1. + py - 4., 2.2, hex(0xFFFFFF))
            }
            pen.line(arc(1., rx, ry, PI, TAU), 3., ink)
        }
    }
}

/// A house: from left to right, its height, whether it has a pointed roof, and its windows with a
/// start of their own and the seconds after which their light goes on again.
struct House {
    x: f32,
    wide: f32,
    high: f32,
    roof: bool,
    lamps: Vec<([f32; 2], f32, f64)>,
}

fn town(wide: f32) -> Vec<House> {
    let mut dice = Dice(12);
    let mut all = Vec::new();
    let mut x = -10.;
    while x < wide {
        let (w, high) = (58. + 70. * dice.next(), 34. + 52. * dice.next());
        let mut lamps = Vec::new();
        for i in 0..((w - 30.) / 21.).ceil() as usize {
            for j in 0..((high - 28.) / 21.).ceil() as usize {
                let place = [14. + 21. * i as f32, 14. + 21. * j as f32];
                lamps.push((place, dice.next(), 40. + 90. * f64::from(dice.next())))
            }
        }
        let roof = dice.next() > 0.45;
        all.push(House {
            x,
            wide: w,
            high,
            roof,
            lamps,
        });
        x += w + 5. * dice.next()
    }
    all
}

pub fn draw(page: Page, now: &str) -> Vec<El> {
    let Page { wide, high, .. } = page;
    let sill = high - 56.;
    // Without room beside the cat the time is over it.
    let narrow = wide < 1000.;
    let lies = if narrow { wide - 225. } else { wide * 0.707 };
    let night = page.soft("cat", [(0., 0x111B3D), (1., 0x2F4372)], move |_, y| {
        y / sill
    });
    let moon = page.still(|pen| {
        let (x, y) = (wide - if narrow { 62. } else { 152. }, 84.);
        pen.fill(disc(x, y, 38.), hex(0xF6EBCB));
        for (dx, dy, r) in [(-12., -10., 8.), (12., 12., 10.), (10., -18., 4.)] {
            pen.fill(disc(x + dx, y + dy, r), hex(0xE2D3AA))
        }
    });
    let mut dice = Dice(12);
    let stars: Vec<[f32; 4]> = (0..(wide * sill / 6400.) as usize)
        .map(|_| {
            let (x, y) = (dice.next() * wide, dice.next() * (sill - 110.));
            [x, y, 0.6 + dice.next(), TAU * dice.next()]
        })
        .collect();
    let (tall, room) = if narrow {
        let tall = if high < 500. { 92. } else { 170. };
        (tall, wide * 0.7)
    } else {
        (126., wide * 0.42)
    };
    let time = time(now, HAND, tall, room);
    let place = if narrow {
        [wide * 0.42, (high * 0.3).max(84.).min(sill - 230.)]
    } else {
        [wide * 0.247, high * 0.36]
    };
    let air = page.moving(8.6, move |pen, t| {
        for &[x, y, r, own] in &stars {
            let c = 0.4 + 0.3 * spin(t, 0.6, own);
            pen.dot(x, y, r, hex(0xDCE6FF).alpha(c))
        }
        for (x, y, long) in [(0., 96., 190.), (520., 54., 150.), (900., 118., 230.)] {
            let far = f64::from(wide + 320.);
            let x = (x + t * 5.).rem_euclid(far) as f32 - 260.;
            let c = hex(0x5F73A6).alpha(0.5);
            pen.dash([x + 8., y + 8.], [x + long, y + 8.], 16., c);
            pen.dash([x + long * 0.24, y - 4.], [x + long * 0.66, y - 4.], 9., c)
        }
        let x = place[0] + pen.drift(18., 270.);
        let y = place[1] + pen.drift(8., 195.);
        pen.at([x, y], 0., [1., 1.], |pen| pen.area(&time, hex(0xF4F1E6)))
    });
    let town = town(wide);
    let window = page.still(|pen| {
        for house in &town {
            let (x, w, top) = (house.x, house.wide, sill - house.high);
            pen.fill(quad(x, top, w, house.high), hex(TOWN));
            if house.roof {
                let roof = [[x - 4., top], [x + w / 2., top - 22.], [x + w + 4., top]];
                pen.fill(roof, hex(TOWN))
            } else {
                pen.fill(quad(x + w * 0.65, top - 14., 10., 15.), hex(TOWN))
            }
        }
        if !narrow {
            pen.fill(quad(wide / 2. - 8., 0., 16., sill), hex(0x3A2430))
        }
        pen.fill(page.band(sill, high - sill), hex(0x7B4B3A));
        pen.fill(page.band(sill, 12.), hex(0x9C644B))
    });
    let (cat, plant) = (Cat::new(), (!narrow).then(plant));
    let life = page.moving(8.6, move |pen, t| {
        for house in &town {
            for &([x, y], own, turn) in &house.lamps {
                if spin(t, std::f64::consts::TAU / turn, TAU * own) > 0.25 {
                    let c = hex(if own > 0.7 { 0xFFCF7A } else { 0xE8A652 });
                    let (x, y) = (house.x + x, sill - house.high + y);
                    if narrow || (x - wide / 2.).abs() > 17. {
                        pen.fill(quad(x, y, 8., 10.), c)
                    }
                }
            }
        }
        if let Some(plant) = &plant {
            pen.at([wide - 86., sill + 6.], 0., [1., 1.], |pen| {
                for (leaf, turn, c) in plant {
                    let turn = turn + 0.02 * spin(t, 0.5, turn * 4.);
                    pen.at([0., -48.], turn, [1., 1.], |pen| pen.area(leaf, hex(*c)))
                }
                let pot = [[-33., -54.], [33., -54.], [25., 0.], [-25., 0.]];
                pen.fill(pot, hex(0xD8D2C4));
                pen.fill(plate(-37., -61., 74., 14., 4.), hex(0xF0EBDD))
            })
        }
        let head = [lies + HEAD[0], sill + HEAD[1] - 3.];
        let fly = fly(t, head);
        let eye = ease((185. - digits::away(fly, head)) / 60.);
        let look = (fly[1] - head[1]).atan2(fly[0] - head[0]);
        pen.at([lies, sill + 5.], 0., [1., 1.], |pen| {
            cat.draw(pen, t, eye, look)
        });
        let [x, y] = fly;
        let light = 0.7 + 0.3 * spin(t, 3., 0.);
        pen.glow(x, y, 24., hex(0xE2FF8C), |part| 0.75 * light * (1. - part));
        pen.dot(x, y, 3.4, hex(0xF6FFD0))
    });
    vec![night, moon, air, window, life]
}

/// Where the firefly is. Its way leads past the head of the cat.
fn fly(t: f64, head: [f32; 2]) -> [f32; 2] {
    [
        head[0] + 28. + 300. * spin(t, 0.31, 0.) + 46. * spin(t, 1.3, 0.),
        head[1] - 112. + 52. * spin(t, 0.47, 1.) + 20. * spin(t, 1.9, 0.),
    ]
}

/// The leaves of the plant with their direction and colour.
fn plant() -> Vec<(Area, f32, u32)> {
    [
        (-0.75, 92., 0x2F7A5B),
        (0.7, 84., 0x2F7A5B),
        (-0.36, 122., 0x3F9A6E),
        (0.32, 112., 0x3F9A6E),
        (0., 136., 0x56B584),
    ]
    .map(|(turn, long, c)| {
        let bend = long * 0.55;
        let leaf = format!("M-5 0Q-15 -{bend} 0 -{long}Q15 -{bend} 5 0Z");
        (cut(&leaf), turn, c)
    })
    .into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_firefly_wakes_the_cat_now_and_then() {
        let near = (0..6000u16)
            .map(|k| fly(f64::from(k) / 10., [0., 0.]))
            .filter(|p| digits::away(*p, [0., 0.]) < 150.)
            .count();
        // It sleeps most of the time.
        assert!((300..3000).contains(&near), "{near}");
    }
}
