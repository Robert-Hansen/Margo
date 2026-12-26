//! Shapes that several themes draw with.
use super::*;

/// A place for something large in the upper half, near `want` (0 to 1 across).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Spot {
    /// The middle of an empty stretch.
    Free(f32),
    /// The line between two widgets.
    Seam(f32),
}

/// `areas` are the widgets as x, y, width and height in cells of the 48 by 12 grid.
pub fn spot(areas: &[[f32; 4]], want: f32) -> Option<Spot> {
    const WIDE: usize = 10;
    let target = want * 48.;
    let near = |a: &f32, b: &f32| (a - target).abs().total_cmp(&(b - target).abs());
    let free = (0..=48 - WIDE)
        .map(|x| x as f32)
        .filter(|x| {
            areas
                .iter()
                .all(|[ax, ay, aw, _]| *ay >= 6. || ax + aw <= *x || *ax >= x + WIDE as f32)
        })
        .map(|x| x + WIDE as f32 / 2.)
        .min_by(near);
    if let Some(x) = free {
        return Some(Spot::Free(x / 48.));
    }
    seams(areas, 5.)
        .into_iter()
        .filter(|x| (4. ..=44.).contains(x))
        .min_by(near)
        .map(|x| Spot::Seam(x / 48.))
}

/// The edges of widgets that no other widget covers in the row of cells `y`.
pub fn seams(areas: &[[f32; 4]], y: f32) -> Vec<f32> {
    let row: Vec<_> = areas
        .iter()
        .filter(|[_, ay, _, ah]| *ay <= y && ay + ah > y)
        .collect();
    let mut list: Vec<f32> = row
        .iter()
        .flat_map(|[x, _, w, _]| [*x, x + w])
        .filter(|e| *e > 0. && *e < 48.)
        .filter(|e| row.iter().all(|[x, _, w, _]| *e <= *x || *e >= x + w))
        .collect();
    list.sort_by(f32::total_cmp);
    list.dedup();
    list
}

/// The strips from side to side that no widget covers, as top and bottom in the 12 rows. On a
/// display that stands upright they are the place for what a theme wants to show.
pub fn strips(areas: &[[f32; 4]]) -> Vec<[f32; 2]> {
    let mut rows: Vec<_> = areas.iter().map(|[_, y, _, h]| [*y, y + h]).collect();
    rows.push([12., 12.]);
    rows.sort_by(|a, b| a[0].total_cmp(&b[0]));
    let mut end = 0f32;
    let mut free = Vec::new();
    for [top, low] in rows {
        if top - end > 0.45 {
            free.push([end, top])
        }
        end = end.max(low)
    }
    free
}

/// The rectangles that no widget covers, as x, y, width and height in cells.
pub fn holes(areas: &[[f32; 4]]) -> Vec<[f32; 4]> {
    let edges = |start: usize, end: f32| {
        let mut all: Vec<f32> = areas
            .iter()
            .flat_map(|a| [a[start], a[start] + a[start + 2]])
            .chain([0., end])
            .map(|e| e.clamp(0., end))
            .collect();
        all.sort_by(f32::total_cmp);
        all.dedup_by(|a, b| (*a - *b).abs() < 0.01);
        all
    };
    let (xs, ys) = (edges(0, 48.), edges(1, 12.));
    let mut free: Vec<Vec<bool>> = ys
        .windows(2)
        .map(|y| {
            let y = f32::midpoint(y[0], y[1]);
            let covered = |x: f32| {
                areas
                    .iter()
                    .any(|a| (a[0]..a[0] + a[2]).contains(&x) && (a[1]..a[1] + a[3]).contains(&y))
            };
            xs.windows(2)
                .map(|x| !covered(f32::midpoint(x[0], x[1])))
                .collect()
        })
        .collect();
    let mut list = Vec::new();
    for top in 0..free.len() {
        for left in 0..xs.len() - 1 {
            if !free[top][left] {
                continue;
            }
            // As far to the right as it goes, and then down.
            let wide = free[top][left..].iter().take_while(|v| **v).count();
            let right = left + wide;
            let high = free[top..]
                .iter()
                .take_while(|row| row[left..right].iter().all(|v| *v))
                .count();
            for row in &mut free[top..top + high] {
                row[left..right].fill(false)
            }
            list.push([
                xs[left],
                ys[top],
                xs[right] - xs[left],
                ys[top + high] - ys[top],
            ]);
        }
    }
    list
}

pub struct Dice(pub u32);

impl Dice {
    pub fn next(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (self.0 >> 8) as f32 / (1u32 << 24) as f32
    }
}

pub fn quad(x: f32, y: f32, w: f32, h: f32) -> Vec<[f32; 2]> {
    vec![[x, y], [x + w, y], [x + w, y + h], [x, y + h]]
}

pub fn oval(x: f32, y: f32, rx: f32, ry: f32) -> Vec<[f32; 2]> {
    (0..36)
        .map(|k| {
            let a = TAU * k as f32 / 36.;
            [x + rx * a.cos(), y + ry * a.sin()]
        })
        .collect()
}

/// A star with four points.
pub fn star(x: f32, y: f32, r: f32) -> Vec<[f32; 2]> {
    (0..8)
        .map(|k| {
            let (a, r) = (PI / 4. * k as f32, if k % 2 == 0 { r } else { r * 0.36 });
            [x + r * a.sin(), y - r * a.cos()]
        })
        .collect()
}

pub fn layer(shape: Shape, w: f32, h: f32) -> El {
    canvas(shape).absolute(0., 0.).size(w, h)
}

/// A round dot for what moves. It costs a small part of a [`disc`], which has to be cut into
/// triangles again for every picture.
pub fn dot(shape: Shape, x: f32, y: f32, r: f32, c: Color) -> Shape {
    // A line that is too short to see, with round ends.
    shape.segment([x, y], [x + 0.001, y], 2. * r, LineCap::Round, c)
}

pub fn disc(x: f32, y: f32, r: f32) -> Vec<[f32; 2]> {
    // Large ones need more corners to look round.
    let n = (r.max(0.).sqrt() * 9.).clamp(24., 160.) as usize;
    (0..n)
        .map(|k| {
            let a = TAU * k as f32 / n as f32;
            [x + r * a.cos(), y + r * a.sin()]
        })
        .collect()
}

/// A plate without its upper right and lower left corner.
pub fn cut(w: f32, h: f32, c: f32) -> Vec<[f32; 2]> {
    vec![[0., 0.], [w - c, 0.], [w, c], [w, h], [c, h], [0., h - c]]
}

/// A rectangle with round corners.
pub fn plate(x: f32, y: f32, w: f32, h: f32, r: f32) -> Vec<[f32; 2]> {
    let r = r.min(w / 2.).min(h / 2.);
    [
        (w - r, r, -90f32),
        (w - r, h - r, 0.),
        (r, h - r, 90.),
        (r, r, 180.),
    ]
    .into_iter()
    .flat_map(|(cx, cy, from)| {
        (0..=8).map(move |j| {
            let a = (from + 11.25 * j as f32).to_radians();
            [x + cx + r * a.cos(), y + cy + r * a.sin()]
        })
    })
    .collect()
}

pub fn polar(c: f32, r: f32, a: f32) -> [f32; 2] {
    let a = a.to_radians();
    [c + r * a.sin(), c - r * a.cos()]
}

/// The size at which `words` fit, for digits that all take the same room.
pub fn fit(words: &str, weight: f32, room: f32, high: f32) -> f32 {
    let sample: String = words
        .chars()
        .map(|c| if c.is_ascii_digit() { '0' } else { c })
        .collect();
    let (w, h) = rune_text::measure(&sample, &[], studio::font(100., weight), None);
    100. * (room / w.max(1.)).min(high / h.max(1.))
}

pub fn corner(w: f32, h: f32, u: f32) -> f32 {
    (56. * u).min(w.min(h) * 0.24)
}

/// The same sky every time. The stars drift, near ones faster than far ones, and each has a
/// brightness of its own that comes and goes. `low` is where the sky ends.
/// Behind the widgets in `areas` they are faint, so that text stays easy to read.
pub fn stars(w: f32, h: f32, low: f32, areas: &[[f32; 4]]) -> El {
    let mut seed = 4u32;
    let mut next = || {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (seed >> 8) as f32 / (1u32 << 24) as f32
    };
    let u = (w.max(h) / 2560.).max(0.09);
    let areas = areas.to_vec();
    let sky: Vec<[f32; 5]> = (0..190)
        .map(|_| [next() * w, next() * low, next(), next(), next()])
        .collect();
    motion::layer(w, h, move |t, mut shape| {
        for (i, &[x, y, size, light, own]) in sky.iter().enumerate() {
            let near = size * size * size;
            let bright = i % 21 == 0;
            let r = (0.8 + 2. * near + if bright { 0.7 } else { 0. }) * u;
            let speed = (2.2 + 9. * near) * u;
            let x = (x as f64 - t * speed as f64).rem_euclid(w as f64) as f32;
            // How far inside a widget the star is, in cells, up to one.
            let (cx, cy) = (x / w * 48., y / h * 12.);
            let depth = areas.iter().fold(0f32, |deep, [ax, ay, aw, ah]| {
                let inside = (cx - ax).min(ax + aw - cx).min(cy - ay).min(ay + ah - cy);
                deep.max(inside.clamp(0., 1.))
            });
            let clear = 1. - depth;
            let pulse = motion::wave(t + 9. * own as f64, 2.5 + 5. * light as f64);
            let glow = (0.3 + 0.6 * light) * (0.72 + 0.28 * pulse) * (0.45 + 0.55 * clear);
            if bright && clear > 0. {
                let long = r * (4.6 + 1.6 * pulse);
                let halo = hex(0xBFD4FF).alpha((0.16 + 0.08 * pulse) * clear);
                shape = dot(shape, x, y, r * 2.6, halo).fill(
                    star(x, y, long),
                    hex(0xFFFFFF).alpha((0.75 + 0.25 * pulse) * clear),
                );
                continue;
            }
            shape = dot(shape, x, y, r, hex(0xFFFFFF).alpha(glow));
        }
        // Now and then one falls.
        let turn = (t + 9.) / 17.;
        let part = (turn.fract() * 17. / 0.9) as f32;
        if part < 1. {
            let n = turn as u32;
            let from = [
                w * (0.1 + 0.8 * motion::chance(2 * n)),
                low * 0.5 * motion::chance(2 * n + 1),
            ];
            let way = [260. * u, 96. * u];
            let at = |p: f32| [from[0] + way[0] * p, from[1] + way[1] * p];
            shape = shape.stroke_with(
                vec![at((part - 0.35).max(0.)), at(part)],
                false,
                2.6 * u,
                LineCap::Round,
                hex(0xFFFFFF).alpha(0.9 * (1. - part)),
            );
        }
        shape
    })
}

/// A widget between sky and ground gets a ground of its own.
pub fn grounded(scene: Scene, base: El, w: f32, h: f32, u: f32) -> El {
    if scene.across {
        base.radius(corner(w, h, u) * 0.6)
            .fill(scene.ground.alpha(0.94))
    } else {
        base
    }
}

/// Gives a drawing its words for people who cannot see it.
pub trait Named {
    fn a11y_label_only(self, label: String) -> El;
}

impl Named for El {
    /// Read out as one thing instead of letter by letter.
    fn a11y_label_only(self, label: String) -> El {
        el().label(label).child(self.a11y_hidden())
    }
}

/// A key of the player in the form of `shape`.
pub fn cap(d: f32, shape: Shape) -> El {
    el().size(d, d)
        .center()
        .child(canvas(shape).absolute(0., 0.).size(d, d))
}

/// The bar of a volume. `x` is the middle of the handle and `level` goes from 0 to 1.
pub struct Rail {
    pub w: f32,
    pub bar: f32,
    pub x: f32,
    pub y: f32,
    pub end: f32,
    pub level: f32,
    pub c: Color,
}

impl Rail {
    /// A line along the bar, from its beginning to `to`.
    pub fn line(&self, shape: Shape, to: f32, bold: f32, c: Color) -> Shape {
        shape.stroke_with(
            vec![[self.bar / 2., self.y], [to, self.y]],
            false,
            bold,
            LineCap::Round,
            c,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn large_things_stay_clear_of_widgets() {
        assert_eq!(spot(&[], 0.5), Some(Spot::Free(0.5)));
        // The right half is empty.
        let left = [[0., 0., 24., 6.]];
        assert_eq!(spot(&left, 0.1), Some(Spot::Free(29. / 48.)));
        // Full: the nearest edge, unless a widget below reaches across it.
        let full = [[0., 0., 16., 6.], [16., 0., 14., 6.], [30., 0., 18., 6.]];
        assert_eq!(spot(&full, 0.6), Some(Spot::Seam(30. / 48.)));
        assert_eq!(spot(&[[0., 0., 48., 12.]], 0.6), None);
        let bridged = [[0., 0., 24., 3.], [24., 0., 24., 3.], [0., 3., 48., 3.]];
        assert_eq!(spot(&bridged, 0.5), None);
    }

    #[test]
    fn holes_are_what_widgets_leave_free() {
        assert_eq!(holes(&[[0., 0., 48., 12.]]), [[0f32; 4]; 0]);
        assert_eq!(holes(&[]), [[0., 0., 48., 12.]]);
        // A gap above and one in the lower right corner.
        let areas = [[0., 0., 14., 6.], [34., 0., 14., 6.], [0., 6., 27., 6.]];
        assert_eq!(holes(&areas), [[14., 0., 20., 6.], [27., 6., 21., 6.]]);
        // Every free cell belongs to one hole, and no covered one does.
        let odd = [[3., 1., 11., 4.], [10., 7., 20., 5.], [30., 2., 9., 6.]];
        let within = |list: &[[f32; 4]], x: f32, y: f32| {
            list.iter()
                .filter(|a| x > a[0] && x < a[0] + a[2] && y > a[1] && y < a[1] + a[3])
                .count()
        };
        let free = holes(&odd);
        for (x, y) in (0..48).flat_map(|x| (0..12).map(move |y| (x as f32 + 0.5, y as f32 + 0.5))) {
            assert_eq!(within(&free, x, y), 1 - within(&odd, x, y), "{x} {y}");
        }
    }
}
