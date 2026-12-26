//! The Earth as a globe that turns slowly, with rough coasts, clouds, and a night side.
use margo_themes_base::prelude::*;
use std::sync::LazyLock;

type Coasts = &'static [&'static [(i16, i16)]];

/// Coasts as longitude and latitude. Rough, because the globe is small.
const LAND: Coasts = &[
    // Africa and Madagascar
    &[
        (-17, 15),
        (-16, 21),
        (-10, 29),
        (-6, 35),
        (3, 37),
        (10, 37),
        (11, 33),
        (19, 30),
        (25, 32),
        (32, 31),
        (35, 27),
        (39, 18),
        (43, 12),
        (51, 12),
        (46, 3),
        (40, -4),
        (40, -15),
        (35, -20),
        (33, -27),
        (27, -34),
        (19, -35),
        (15, -27),
        (12, -17),
        (13, -6),
        (9, 1),
        (9, 4),
        (4, 6),
        (-5, 5),
        (-9, 5),
        (-14, 10),
    ],
    &[(49, -12), (50, -16), (47, -25), (44, -24), (44, -17)],
    // Europe and Asia
    &[
        (-9, 37),
        (-9, 43),
        (-2, 44),
        (-4, 48),
        (3, 51),
        (8, 54),
        (9, 57),
        (11, 54),
        (20, 55),
        (24, 59),
        (28, 60),
        (22, 61),
        (24, 65),
        (18, 62),
        (16, 57),
        (12, 57),
        (10, 59),
        (5, 60),
        (8, 64),
        (15, 68),
        (25, 71),
        (40, 67),
        (60, 69),
        (70, 73),
        (85, 74),
        (105, 77),
        (130, 72),
        (160, 70),
        (180, 68),
        (178, 63),
        (163, 60),
        (160, 54),
        (156, 52),
        (156, 60),
        (142, 59),
        (136, 54),
        (140, 48),
        (131, 43),
        (128, 38),
        (129, 35),
        (126, 36),
        (121, 39),
        (118, 38),
        (122, 37),
        (119, 34),
        (121, 30),
        (115, 23),
        (108, 21),
        (109, 13),
        (105, 9),
        (101, 13),
        (103, 2),
        (99, 8),
        (97, 17),
        (91, 22),
        (86, 20),
        (80, 14),
        (78, 8),
        (73, 17),
        (72, 21),
        (67, 25),
        (57, 26),
        (51, 29),
        (56, 25),
        (59, 22),
        (52, 16),
        (44, 13),
        (39, 21),
        (35, 28),
        (36, 36),
        (28, 37),
        (27, 41),
        (24, 38),
        (21, 37),
        (19, 42),
        (13, 45),
        (18, 40),
        (16, 38),
        (10, 44),
        (3, 43),
        (0, 39),
        (-5, 36),
    ],
    // Britain, Iceland and Japan
    &[
        (-5, 50),
        (1, 51),
        (0, 53),
        (-2, 57),
        (-5, 58),
        (-5, 55),
        (-3, 53),
    ],
    &[(-22, 64), (-14, 65), (-16, 66), (-22, 66)],
    &[
        (131, 32),
        (136, 34),
        (141, 36),
        (141, 41),
        (145, 43),
        (141, 45),
        (139, 39),
        (133, 35),
    ],
    // The islands to the south of Asia, Australia and New Zealand
    &[(109, 1), (113, 3), (118, 6), (117, 0), (115, -4), (110, -3)],
    &[
        (95, 5),
        (101, 1),
        (106, -5),
        (114, -8),
        (106, -7),
        (100, -2),
    ],
    &[
        (131, -1),
        (141, -3),
        (148, -7),
        (150, -10),
        (141, -9),
        (135, -4),
    ],
    &[
        (114, -22),
        (122, -18),
        (130, -12),
        (136, -12),
        (136, -15),
        (140, -17),
        (142, -11),
        (146, -19),
        (153, -26),
        (150, -37),
        (144, -39),
        (138, -35),
        (131, -31),
        (124, -33),
        (115, -34),
    ],
    &[(167, -46), (173, -43), (178, -38), (173, -35), (172, -41)],
    // North and South America
    &[
        (-168, 66),
        (-156, 71),
        (-130, 70),
        (-110, 68),
        (-95, 69),
        (-82, 68),
        (-87, 64),
        (-94, 60),
        (-88, 57),
        (-82, 55),
        (-79, 52),
        (-77, 60),
        (-70, 61),
        (-62, 57),
        (-56, 52),
        (-65, 49),
        (-61, 46),
        (-70, 43),
        (-74, 40),
        (-76, 35),
        (-81, 31),
        (-80, 25),
        (-83, 30),
        (-90, 30),
        (-97, 27),
        (-97, 21),
        (-94, 18),
        (-88, 21),
        (-88, 16),
        (-83, 14),
        (-78, 9),
        (-83, 8),
        (-92, 14),
        (-105, 20),
        (-112, 29),
        (-110, 23),
        (-117, 33),
        (-124, 40),
        (-124, 48),
        (-135, 58),
        (-150, 60),
        (-164, 55),
        (-160, 59),
        (-166, 62),
    ],
    &[
        (-77, 8),
        (-72, 12),
        (-62, 10),
        (-51, 4),
        (-35, -6),
        (-39, -15),
        (-41, -22),
        (-48, -27),
        (-54, -34),
        (-58, -38),
        (-65, -42),
        (-68, -50),
        (-66, -55),
        (-74, -52),
        (-73, -38),
        (-70, -20),
        (-76, -14),
        (-81, -5),
        (-79, 1),
    ],
];

const DESERT: Coasts = &[
    &[
        (-15, 18),
        (-13, 25),
        (-8, 30),
        (-1, 33),
        (4, 31),
        (9, 32),
        (14, 29),
        (22, 31),
        (31, 30),
        (34, 24),
        (32, 19),
        (25, 18),
        (20, 15),
        (12, 17),
        (5, 16),
        (-3, 18),
        (-9, 16),
    ],
    &[
        (38, 28),
        (44, 30),
        (49, 25),
        (54, 22),
        (51, 18),
        (45, 18),
        (41, 21),
    ],
    &[
        (56, 41),
        (63, 44),
        (72, 43),
        (80, 41),
        (88, 45),
        (98, 44),
        (108, 43),
        (103, 40),
        (93, 38),
        (82, 37),
        (70, 38),
        (62, 35),
    ],
    &[
        (118, -23),
        (124, -20),
        (131, -20),
        (139, -23),
        (141, -28),
        (134, -30),
        (126, -29),
    ],
    &[
        (-116, 37),
        (-110, 40),
        (-106, 36),
        (-104, 29),
        (-108, 28),
        (-111, 32),
    ],
];

const SEAS: Coasts = &[
    &[(28, 42), (31, 46), (38, 46), (41, 42), (34, 42)],
    &[(47, 45), (52, 46), (53, 40), (50, 37), (49, 41)],
];

const ICE: Coasts = &[
    &[
        (-73, 78),
        (-60, 82),
        (-30, 83),
        (-18, 77),
        (-22, 70),
        (-40, 65),
        (-44, 60),
        (-52, 65),
        (-55, 72),
    ],
    &[
        (0, 82),
        (40, 81),
        (80, 83),
        (120, 81),
        (160, 80),
        (200, 79),
        (240, 81),
        (280, 82),
        (320, 84),
    ],
    &[
        (0, -70),
        (40, -68),
        (80, -67),
        (120, -67),
        (160, -71),
        (200, -76),
        (240, -74),
        (280, -72),
        (300, -65),
        (320, -76),
    ],
];

type Line = Vec<(f32, f32)>;

/// All coasts with round corners, and the colour and strength of each kind.
static GROUND: LazyLock<Vec<(Vec<Line>, u32, f32)>> = LazyLock::new(|| {
    [
        (LAND, 0x3E8B53, 1.),
        (DESERT, 0xCDB077, 0.75),
        (SEAS, 0x2262BE, 1.),
        (ICE, 0xEEF4FA, 1.),
    ]
    .map(|(lists, c, light)| {
        let lines = lists.iter().map(|list| {
            let points: Line = list.iter().map(|&(a, b)| (a as f32, b as f32)).collect();
            rounded(&rounded(&points))
        });
        (lines.collect(), c, light)
    })
    .into()
});

/// Weather: the middle, how far it reaches east and north, and how it leans.
const CLOUDS: [[f32; 5]; 17] = [
    [-20., 50., 26., 7., 0.16],
    [15., 60., 20., 5., -0.12],
    [70., 50., 24., 6., 0.12],
    [130., 42., 28., 7., 0.18],
    [190., 48., 30., 8., -0.12],
    [250., 46., 24., 6., 0.15],
    [300., 36., 22., 7., 0.2],
    [5., 4., 17., 6., 0.04],
    [42., -8., 14., 5., -0.06],
    [100., 3., 20., 7., 0.05],
    [160., 9., 24., 5., -0.04],
    [215., 7., 26., 5., 0.04],
    [290., -4., 18., 7., 0.06],
    [-15., -38., 30., 8., -0.15],
    [55., -42., 28., 8., 0.13],
    [140., -46., 32., 8., -0.12],
    [240., -42., 32., 8., 0.13],
];

/// The clouds, each of a few wisps next to each other.
static AIR: LazyLock<Vec<((f32, f32), Vec<Line>)>> = LazyLock::new(|| {
    let mut dice = Dice(11);
    let wisps = CLOUDS.map(|[lon, lat, wide, high, lean]| {
        let all = (0..8).map(|k| {
            let up = (k as f32 / 3.5 - 1.) * high;
            // Shorter at the top and at the bottom.
            let wide = wide * (1.15 - 0.7 * (up / high).powi(2));
            let (long, thick) = (wide * (0.3 + 0.35 * dice.next()), 1.3 + 2.4 * dice.next());
            let (east, phase) = ((dice.next() - 0.5) * wide * 0.9, TAU * dice.next());
            (0..14)
                .map(|j| {
                    let (sin, cos) = (TAU * j as f32 / 14.).sin_cos();
                    let far = east + cos * long;
                    let bend = 1.5 * (far * 0.09 + phase).sin();
                    (lon + far, lat + up + lean * far + bend + thick * sin)
                })
                .collect()
        });
        ((lon, lat), all.collect())
    });
    wisps.into()
});

/// How far the globe is tipped towards us, and to the side.
const TIP: f32 = 0.32;
const LEAN: f32 = -0.3;

/// Where the globe is, and how large.
pub type Globe = [f32; 3];

/// A place on the globe, which leans a little, on the display.
fn on([x, y, r]: Globe, [a, b]: [f32; 2]) -> [f32; 2] {
    let (sin, cos) = LEAN.sin_cos();
    [x + r * (a * cos - b * sin), y + r * (a * sin + b * cos)]
}

/// The air and the sea. They and the night stay where they are, so they are drawn only once.
pub fn sea(globe: Globe) -> El {
    const REACH: f32 = 1.16;
    painted(("sea", 0), globe, REACH, |p, fine| {
        let [a, b] = straight(p);
        let far = a.hypot(b);
        let inside = ease(1. + fine, 1. - fine, far);
        // More air shows on the side of the sun.
        let air = ((REACH - far) / (REACH - 1.)).clamp(0., 1.);
        Dot::default()
            .over(0x58A6FF, air.powi(2) * (0.5 - 0.22 * a))
            .over(0x15489C, inside)
            // It is brighter where the sun stands high.
            .over(
                0x3585E6,
                0.75 * inside * ease(1.05, 0., (a + 0.42).hypot(b + 0.12)),
            )
    })
}

/// Land and clouds at the moment `t`. The Earth turns once in a minute, the clouds a little
/// faster.
pub fn land(mut shape: Shape, globe: Globe, t: f64) -> Shape {
    let turned = |speed: f64| (t * speed).rem_euclid(360.) as f32 - 18.;
    let (ground, air) = (turned(6.), turned(6.6));
    let place = |line: &[(f32, f32)], turn: f32| -> Option<Vec<[f32; 2]>> {
        let mut shown = front(line, turn)?;
        // Points closer together than anyone can see only take time.
        shown.dedup_by(|a, b| (a[0] - b[0]).hypot(a[1] - b[1]) < 0.016);
        Some(shown.into_iter().map(|p| on(globe, p)).collect())
    };
    for (lines, c, light) in GROUND.iter() {
        for line in lines.iter().filter_map(|line| place(line, ground)) {
            shape = shape.fill(line, hex(*c).alpha(*light))
        }
    }
    for (middle, wisps) in AIR.iter() {
        // They fade before they reach the edge.
        let [a, b, near] = facing(*middle, air);
        let light = (near * 2.4).min(1.) * 0.3;
        // The night hides those far around on the right.
        if light <= 0. || a > 0.86 * (1. - b * b).sqrt() {
            continue;
        }
        for line in wisps.iter().filter_map(|line| place(line, air)) {
            shape = shape.fill(line, hex(0xFFFFFF).alpha(light))
        }
    }
    shape
}

/// The side that the sun does not reach.
pub fn night(globe: Globe) -> El {
    painted(("night", 0), globe, 1.03, |p, fine| {
        let [a, b] = straight(p);
        // How far it is around the globe, from -1 to 1 at this height.
        let around = a / (1. - b * b).max(0.0001).sqrt();
        let inside = ease(1. + 2. * fine, 1., a.hypot(b));
        Dot::default().over(0x02050F, 0.93 * ease(-0.25, 0.75, around) * inside)
    })
}

/// The place in a picture as if the globe did not lean.
fn straight([x, y]: [f32; 2]) -> [f32; 2] {
    let (sin, cos) = LEAN.sin_cos();
    [x * cos + y * sin, y * cos - x * sin]
}

/// Cuts the corners of a coast.
fn rounded(points: &[(f32, f32)]) -> Line {
    let next = points.iter().cycle().skip(1);
    let sides = points.iter().zip(next);
    sides
        .flat_map(|(&(a, b), &(c, d))| {
            // Rings around a pole go on after a whole turn.
            let c = c + if a - c > 180. { 360. } else { 0. };
            [0.25, 0.75].map(|p| (a + (c - a) * p, b + (d - b) * p))
        })
        .collect()
}

/// A place on a globe of size 1: to the right, down, and towards us.
fn facing((lon, lat): (f32, f32), turn: f32) -> [f32; 3] {
    let (tip_sin, tip_cos) = TIP.sin_cos();
    let (up, flat) = lat.to_radians().sin_cos();
    let (sin, cos) = (lon + turn).to_radians().sin_cos();
    let near = flat * cos;
    [
        flat * sin,
        near * tip_sin - up * tip_cos,
        up * tip_sin + near * tip_cos,
    ]
}

/// The part of an area that faces us. Where it goes behind, it ends along the edge.
fn front(line: &[(f32, f32)], turn: f32) -> Option<Vec<[f32; 2]>> {
    let points: Vec<_> = line.iter().map(|p| facing(*p, turn)).collect();
    let n = points.len();
    let behind = |i: usize| points[i % n][2] <= 0.;
    if !(0..n).any(behind) {
        return Some(points.iter().map(|[x, y, _]| [*x, *y]).collect());
    }
    // Start with the first point after a part that is behind.
    let start = (0..n).find(|&i| behind(i) && !behind(i + 1))? + 1;
    // The angle at which it crosses the edge.
    let cross = |i: usize| {
        let ([ax, ay, az], [bx, by, bz]) = (points[i % n], points[(i + 1) % n]);
        let p = az / (az - bz);
        (ay + (by - ay) * p).atan2(ax + (bx - ax) * p)
    };
    let mut shown: Vec<[f32; 2]> = Vec::new();
    let mut left = None;
    for i in start..start + n {
        if !behind(i) {
            // Not quite at the edge, so that it does not cross what ends there.
            let [x, y, _] = points[i % n];
            let near = (0.998 / x.hypot(y).max(0.001)).min(1.);
            shown.push([x * near, y * near])
        }
        if !behind(i) && behind(i + 1) {
            left = Some(cross(i))
        }
        if let Some(from) = left
            && behind(i)
            && !behind(i + 1)
        {
            let way = (cross(i) - from + PI).rem_euclid(TAU) - PI;
            // The same points for all, so that two parts of a coast there lie on each other.
            const STEP: f32 = TAU / 90.;
            let (low, high) = (from.min(from + way), from.max(from + way));
            let first = (low / STEP).ceil() as i32;
            let last = (high / STEP).floor() as i32;
            let mut arc: Vec<_> = (first..=last).map(|k| k.rem_euclid(90)).collect();
            if way < 0. {
                arc.reverse()
            }
            let arc = arc.into_iter().map(|k| k as f32 * STEP);
            let ends = [from, cross(i)];
            let all = ends[..1].iter().copied().chain(arc).chain([ends[1]]);
            shown.extend(all.map(|a| [a.cos(), a.sin()]));
            left = None
        }
    }
    // Slivers at the edge are not worth drawing, and some come out as a square.
    shown.dedup_by(|a, b| (a[0] - b[0]).hypot(a[1] - b[1]) < 0.002);
    let next = shown.iter().cycle().skip(1);
    let (mut area, mut around) = (0f32, 0f32);
    for ([ax, ay], [bx, by]) in shown.iter().zip(next) {
        area += ax * by - bx * ay;
        around += (bx - ax).hypot(by - ay)
    }
    (area.abs() > 0.012 * around).then_some(shown)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_leaves_the_globe() {
        let coasts = GROUND.iter().flat_map(|(lines, ..)| lines);
        let clouds = AIR.iter().flat_map(|(_, wisps)| wisps);
        for line in coasts.chain(clouds) {
            for turn in 0..72 {
                let Some(shown) = front(line, 5. * turn as f32) else {
                    continue;
                };
                assert!(shown.iter().all(|[x, y]| x.hypot(*y) < 1.001));
            }
        }
        // What is on the other side is not drawn.
        let island = [(170., -5.), (190., -5.), (190., 5.), (170., 5.)];
        assert!(front(&island, 0.).is_none());
        assert!(front(&island, 180.).is_some());
    }
}
