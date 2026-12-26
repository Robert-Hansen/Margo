//! The bodies of the dice, how they turn, and the numbers on them.
use super::*;

pub type V = [f32; 3];

fn dot(a: V, b: V) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn sub(a: V, b: V) -> V {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn add(a: V, b: V, k: f32) -> V {
    [a[0] + b[0] * k, a[1] + b[1] * k, a[2] + b[2] * k]
}

fn cross(a: V, b: V) -> V {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn norm(a: V) -> V {
    let l = dot(a, a).sqrt();
    a.map(|x| x / l)
}

pub struct Face {
    /// Its corners, one after the other.
    pub corners: Vec<V>,
    middle: V,
    normal: V,
    /// Where the top of the number points.
    up: V,
    right: V,
    pub value: i32,
}

impl Face {
    fn new(sides: i32, normal: V, mut corners: Vec<V>) -> Self {
        let share = 1. / corners.len() as f32;
        let middle = corners.iter().fold([0.; 3], |sum, &p| add(sum, p, share));
        let x = norm(sub(corners[0], middle));
        let y = cross(normal, x);
        let angle = |p: V| dot(sub(p, middle), y).atan2(dot(sub(p, middle), x));
        corners.sort_by(|&a, &b| angle(a).total_cmp(&angle(b)));
        // The number stands upright below a corner, on a cube below an edge.
        let far = |p: V| dot(sub(p, middle), sub(p, middle));
        let mut top = corners[0];
        for &p in &corners {
            if far(p) > far(top) + 0.001 {
                top = p
            }
        }
        if sides == 6 {
            top = add(corners[0], corners[1], 1.).map(|v| v / 2.)
        }
        let up = norm(sub(top, middle));
        Self {
            corners,
            middle,
            normal,
            up,
            right: cross(up, normal),
            value: 0,
        }
    }

    fn turned(&self, turn: impl Fn(V) -> V) -> Self {
        Self {
            corners: self.corners.iter().map(|&p| turn(p)).collect(),
            middle: turn(self.middle),
            normal: turn(self.normal),
            up: turn(self.up),
            right: turn(self.right),
            value: self.value,
        }
    }

    /// Whether it looks at us.
    pub fn front(&self) -> bool {
        dot(self.normal, sub([0., 0., 1. / LENS], self.corners[0])) > 0.
    }

    /// Its corners, moved towards the middle.
    pub fn inset(&self, k: f32) -> Vec<V> {
        let towards = |&p: &V| add(self.middle, sub(p, self.middle), k);
        self.corners.iter().map(towards).collect()
    }

    /// A point on the face, from its middle.
    pub fn at(&self, [x, y]: Point) -> V {
        add(add(self.middle, self.right, x), self.up, y)
    }

    /// How much light falls on it, from 0 to 1.
    pub fn light(&self) -> f32 {
        0.5 + 0.5 * dot(self.normal, norm([-0.42, 0.62, 0.66]))
    }
}

fn points(sides: i32) -> Vec<V> {
    let mut points = vec![];
    if sides == 10 {
        let c = (TAU / 10.).cos();
        let h = (1. - c) / (1. + c);
        points.extend([[0., 0., 1.], [0., 0., -1.]]);
        for i in 0..10 {
            let t = TAU * i as f32 / 10.;
            points.push([t.cos(), t.sin(), if i % 2 == 0 { h } else { -h }])
        }
        return points;
    }
    let phi = f32::midpoint(1., 5f32.sqrt());
    for a in [-1., 1.] {
        for b in [-1., 1.] {
            if matches!(sides, 4 | 6 | 12) {
                for c in [-1., 1.] {
                    if sides != 4 || a * b * c > 0. {
                        points.push([a, b, c])
                    }
                }
            }
            if matches!(sides, 12 | 20) {
                let x = if sides == 12 { a / phi } else { a };
                let y = b * phi;
                points.extend([[0., x, y], [y, 0., x], [x, y, 0.]])
            }
        }
        if sides == 8 {
            points.extend([[a, 0., 0.], [0., a, 0.], [0., 0., a]])
        }
    }
    points.into_iter().map(norm).collect()
}

pub fn model(sides: i32) -> Vec<Face> {
    let points = points(sides);
    // A convex face is a supporting plane. Group coplanar vertices, then
    // order them around the face centre to draw one flat-shaded polygon.
    let mut faces = Vec::new();
    for i in 0..points.len() {
        for j in i + 1..points.len() {
            for k in j + 1..points.len() {
                let a = points[i];
                let across = cross(sub(points[j], a), sub(points[k], a));
                if dot(across, across) < 1e-6 {
                    continue;
                }
                let mut normal = norm(across);
                if dot(normal, a) < 0. {
                    normal = normal.map(|x| -x)
                }
                let dist = |p: V| dot(normal, sub(p, a));
                if points.iter().any(|&p| dist(p) > 0.0001) {
                    continue;
                }
                let on: Vec<_> = (0..points.len())
                    .filter(|&p| dist(points[p]).abs() < 0.0001)
                    .collect();
                if on[..3] == [i, j, k] {
                    let corners = on.iter().map(|&p| points[p]).collect();
                    faces.push(Face::new(sides, normal, corners))
                }
            }
        }
    }
    number(sides, &mut faces);
    faces
}

/// Opposite faces add up to one more than the highest number, as on a real die.
fn number(sides: i32, faces: &mut [Face]) {
    let (mut low, mut high) = (1, sides);
    for i in 0..faces.len() {
        if faces[i].value != 0 {
            continue;
        }
        faces[i].value = low;
        low += 1;
        let normal = faces[i].normal;
        if let Some(back) = faces
            .iter_mut()
            .find(|f| f.value == 0 && dot(f.normal, normal) < -0.999)
        {
            back.value = high;
            high -= 1
        }
    }
}

/// All faces with this part of the turning `left`. At the end `value` looks at us, the right way up.
pub fn rolled(faces: &[Face], value: i32, left: f32, tilt: Point) -> Vec<Face> {
    let Some(to) = faces.iter().find(|f| f.value == value) else {
        return vec![];
    };
    // Each result comes from another side.
    let way = if value % 2 == 0 { -1. } else { 1. };
    let around_y = |angle: f32, [x, y, z]: V| {
        let (s, c) = angle.sin_cos();
        [c * x + s * z, y, c * z - s * x]
    };
    let around_x = |angle: f32, [x, y, z]: V| {
        let (s, c) = angle.sin_cos();
        [x, c * y - s * z, s * y + c * z]
    };
    let turn = |p: V| {
        let p = [dot(p, to.right), dot(p, to.up), dot(p, to.normal)];
        let p = around_x(TAU * 1.25 * left, around_y(TAU * 1.5 * left * way, p));
        around_x(tilt[1], around_y(tilt[0], p))
    };
    faces.iter().map(|f| f.turned(turn)).collect()
}

/// How much larger things look that are nearer.
const LENS: f32 = 0.24;

/// Where points of a die around `centre` lie on the screen.
pub fn lens([cx, cy]: Point, r: f32) -> impl Fn(V) -> Point {
    move |[x, y, z]| {
        let k = r / (1. - z * LENS);
        [cx + k * x, cy - k * y]
    }
}

fn arc([cx, cy]: Point, [rx, ry]: Point, from: f32, to: f32) -> Vec<Point> {
    const STEPS: usize = 20;
    (0..=STEPS)
        .map(|i| {
            let a = (from + (to - from) * i as f32 / STEPS as f32).to_radians();
            [cx + rx * a.cos(), cy + ry * a.sin()]
        })
        .collect()
}

/// The lines of a digit, one unit high around the middle.
fn digit(n: i32) -> Vec<Vec<Point>> {
    let joined = |parts: [Vec<Point>; 2]| vec![parts.concat()];
    match n {
        0 => vec![arc([0., 0.], [0.29, 0.5], 0., 360.)],
        1 => vec![vec![[-0.17, 0.3], [0.05, 0.5], [0.05, -0.5]]],
        2 => joined([
            arc([0., 0.22], [0.28, 0.28], 165., -35.),
            vec![[-0.3, -0.5], [0.3, -0.5]],
        ]),
        3 => joined([
            arc([0., 0.25], [0.25, 0.25], 150., -90.),
            arc([0., -0.23], [0.29, 0.27], 85., -150.),
        ]),
        4 => vec![vec![[0.13, -0.5], [0.13, 0.5], [-0.32, -0.2], [0.32, -0.2]]],
        5 => joined([
            vec![[0.25, 0.5], [-0.22, 0.5], [-0.26, 0.05]],
            arc([0., -0.18], [0.3, 0.32], 128., -145.),
        ]),
        6 => vec![
            arc([0., -0.2], [0.29, 0.3], 0., 360.),
            vec![[0.14, 0.5], [-0.04, 0.32], [-0.2, 0.08], [-0.29, -0.2]],
        ],
        7 => vec![vec![[-0.3, 0.5], [0.3, 0.5], [-0.08, -0.5]]],
        8 => vec![
            arc([0., 0.26], [0.24, 0.24], 0., 360.),
            arc([0., -0.23], [0.29, 0.27], 0., 360.),
        ],
        // Nine is a six upside down.
        _ => {
            let mut lines = digit(6);
            for p in lines.iter_mut().flatten() {
                *p = p.map(|v| -v)
            }
            lines
        }
    }
}

/// The lines of a number. A bar tells 6 from 9 where a die has both.
pub fn figures(n: i32, sides: i32) -> Vec<Vec<Point>> {
    const PITCH: f32 = 0.74;
    if n >= 10 {
        let mut lines = vec![];
        for (n, dx) in [(n / 10, -PITCH / 2.), (n % 10, PITCH / 2.)] {
            for mut line in digit(n) {
                for p in &mut line {
                    p[0] += dx
                }
                lines.push(line)
            }
        }
        return lines;
    }
    let mut lines = digit(n);
    if sides > 8 && matches!(n, 6 | 9) {
        lines.push(vec![[-0.24, -0.72], [0.24, -0.72]])
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    const DICE: [(i32, usize); 6] = [(4, 3), (6, 4), (8, 3), (10, 4), (12, 5), (20, 3)];

    #[test]
    fn real_polyhedra() {
        for (sides, corners) in DICE {
            let faces = model(sides);
            assert_eq!(faces.len(), sides as usize);
            assert!(faces.iter().all(|f| f.corners.len() == corners));
            let mut values: Vec<_> = faces.iter().map(|f| f.value).collect();
            values.sort_unstable();
            assert!(values.into_iter().eq(1..=sides));
        }
    }

    #[test]
    fn opposite_faces_add_up() {
        for (sides, _) in &DICE[1..] {
            let faces = model(*sides);
            for f in &faces {
                let back = faces.iter().find(|g| dot(g.normal, f.normal) < -0.999);
                assert_eq!(back.map(|g| g.value + f.value), Some(sides + 1));
            }
        }
    }

    #[test]
    fn the_result_lands_upright_in_front() {
        for (sides, _) in DICE {
            let faces = model(sides);
            for value in 1..=sides {
                let landed = rolled(&faces, value, 0., [0., 0.]);
                let top = landed.iter().find(|f| f.value == value).unwrap();
                assert!(top.normal[2] > 0.999 && top.up[1] > 0.999 && top.right[0] > 0.999);
            }
        }
    }
}
