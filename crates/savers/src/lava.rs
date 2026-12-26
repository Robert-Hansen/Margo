//! Warm wax rises and sinks. Where it meets the time, they swap colours.
use super::*;

/// The distance between the points where the wax is measured.
const CELL: f32 = 8.;
/// How many of them it is measured beyond the edges, where the outlines close.
const EXTRA: f32 = 3.;
/// How many dots of the display an outline may be off. Each point of it costs time in every picture.
const OFF: f32 = 0.4;

/// All lines are as thick as each other, like the wax.
const HAND: Hand = Hand {
    down: 0.27,
    across: 0.27,
    gap: 0.08,
    wide: 1.3,
    round: true,
};

struct Blob {
    x: f32,
    r: f32,
    /// Seconds from the bottom to the top and back.
    turn: f64,
    start: f32,
}

impl Blob {
    /// It rests for a while at the top and at the bottom, where it cools and warms.
    fn at(&self, t: f64, high: f32) -> [f32; 2] {
        let wave = spin(t, std::f64::consts::TAU / self.turn, self.start);
        let up = (wave * 1.25).clamp(-1., 1.);
        let up = up * (1.5 - 0.5 * up * up);
        let x = self.x + 58. * spin(t, 0.11, self.start * 3.);
        [x, high * (0.5 - 0.53 * up)]
    }
}

/// Where a value on a grid passes 1, as lines all the way round.
fn rims(values: &[f32], columns: usize, cell: f32) -> Vec<Vec<[f32; 2]>> {
    let rows = values.len() / columns;
    // For each edge between two points of the grid: where it is crossed, and the edge after it.
    // Those that go across have even numbers, those that go down odd ones.
    let mut next = vec![usize::MAX; values.len() * 2];
    let mut at = vec![[0f32; 2]; values.len() * 2];
    for j in 0..rows - 1 {
        for i in 0..columns - 1 {
            let n = j * columns + i;
            let corners = [n, n + 1, n + columns + 1, n + columns];
            let on = corners.map(|c| values[c] > 1.);
            if on == [on[0]; 4] {
                continue;
            }
            let edges = [n * 2, (n + 1) * 2 + 1, (n + columns) * 2, n * 2 + 1];
            for e in 0..4 {
                let f = (e + 1) % 4;
                if !on[e] || on[f] {
                    continue;
                }
                let place = |c: usize| [(c % columns) as f32, (c / columns) as f32];
                let (a, b) = (place(corners[e]), place(corners[f]));
                let (va, vb) = (values[corners[e]], values[corners[f]]);
                let p = (1. - va) / (vb - va);
                at[edges[e]] = [0, 1].map(|k| (a[k] + (b[k] - a[k]) * p) * cell);
                let back = (1..4)
                    .map(|k| (e + k) % 4)
                    .find(|&g| !on[g] && on[(g + 1) % 4]);
                next[edges[e]] = back.map_or(usize::MAX, |g| edges[g])
            }
        }
    }
    let mut all = Vec::new();
    for from in 0..next.len() {
        let mut rim = Vec::new();
        let mut edge = from;
        while next[edge] != usize::MAX {
            rim.push(at[edge]);
            edge = std::mem::replace(&mut next[edge], usize::MAX)
        }
        if rim.len() > 2 {
            all.push(rim)
        }
    }
    all
}

/// The outlines of all wax at a moment.
fn wax(blobs: &[Blob], t: f64, page: Page) -> Vec<Vec<[f32; 2]>> {
    let Page { wide, high, .. } = page;
    let (columns, rows) = ((wide / CELL) as usize + 7, (high / CELL) as usize + 7);
    let mut values = vec![0f32; columns * rows];
    for j in 1..rows - 1 {
        let y = (j as f32 - EXTRA) * CELL;
        // Some always lies at the bottom and hangs from the top.
        let (low, top) = (((y - high) / 12.).exp(), (-y / 12.).exp());
        let swell = 0.16 * (((y - high) / 20.).exp() + (-y / 20.).exp());
        for i in 1..columns - 1 {
            let x = (i as f32 - EXTRA) * CELL;
            values[j * columns + i] = 0.9 * low + 0.6 * top + swell * (x / 90.).sin()
        }
    }
    for blob in blobs {
        let ([bx, by], r) = (blob.at(t, high), blob.r * blob.r);
        for j in 1..rows - 1 {
            let dy = ((j as f32 - EXTRA) * CELL - by) * 0.9;
            // Too far away to matter.
            if dy.abs() > blob.r * 3.2 {
                continue;
            }
            for i in 1..columns - 1 {
                let dx = (i as f32 - EXTRA) * CELL - bx;
                values[j * columns + i] += (r / (dx * dx + dy * dy + 60.)).powi(2)
            }
        }
    }
    // Rises as evenly as the distance, so that the outline lies right between two points.
    for v in &mut values {
        *v = 2. - 1. / v.max(0.01).sqrt().sqrt()
    }
    let mut rims = rims(&values, columns, CELL);
    for [x, y] in rims.iter_mut().flatten() {
        *x -= EXTRA * CELL;
        *y -= EXTRA * CELL
    }
    rims
}

/// The outlines of the time in one piece, which other outlines can be laid over.
fn words(now: &str, high: f32, room: f32, off: f32) -> Vec<Vec<[f32; 2]>> {
    const FINE: f32 = 2.5;
    let parts = digits::parts(now, HAND, high, room);
    let (mut from, mut to) = ([f32::MAX; 2], [f32::MIN; 2]);
    for (a, b, r) in &parts {
        for k in 0..2 {
            from[k] = from[k].min(a[k].min(b[k]) - r - 2. * FINE);
            to[k] = to[k].max(a[k].max(b[k]) + r + 2. * FINE)
        }
    }
    let count = |k: usize| ((to[k] - from[k]) / FINE).ceil().max(0.) as usize + 1;
    let (columns, rows) = (count(0), count(1));
    let mut values = vec![0f32; columns * rows];
    for (a, b, r) in &parts {
        // Only the points that it reaches.
        let near = |k: usize, n: usize| {
            let low = (a[k].min(b[k]) - r * 1.3 - from[k]) / FINE;
            let end = (a[k].max(b[k]) + r * 1.3 - from[k]) / FINE;
            low.max(0.) as usize..=(end as usize).min(n - 1)
        };
        let way = [b[0] - a[0], b[1] - a[1]];
        let long = (way[0] * way[0] + way[1] * way[1]).max(1e-6);
        for j in near(1, rows) {
            for i in near(0, columns) {
                let p = [from[0] + i as f32 * FINE, from[1] + j as f32 * FINE];
                let on = ((p[0] - a[0]) * way[0] + (p[1] - a[1]) * way[1]) / long;
                let on = on.clamp(0., 1.);
                let far = digits::away(p, [a[0] + way[0] * on, a[1] + way[1] * on]);
                let value = &mut values[j * columns + i];
                *value = value.max(2. - far / r)
            }
        }
    }
    let mut rims = rims(&values, columns, FINE);
    for rim in &mut rims {
        for p in rim.iter_mut() {
            *p = [p[0] + from[0], p[1] + from[1]]
        }
        *rim = plain(rim, off)
    }
    rims
}

/// The same outline without the points that lie on a line between others, give or take `by`.
fn plain(points: &[[f32; 2]], by: f32) -> Vec<[f32; 2]> {
    let mut kept = vec![points[0]];
    let mut from = 0;
    for to in 2..points.len() {
        let (a, b) = (points[from], points[to]);
        let long = digits::away(a, b).max(1e-6);
        let off = |p: &[f32; 2]| {
            ((p[0] - a[0]) * (b[1] - a[1]) - (p[1] - a[1]) * (b[0] - a[0])).abs() / long
        };
        if points[from + 1..to].iter().any(|p| off(p) > by) {
            from = to - 1;
            kept.push(points[from])
        }
    }
    kept.push(points[points.len() - 1]);
    kept
}

pub fn draw(page: Page, now: &str) -> Vec<El> {
    let Page { wide, high, .. } = page;
    let back = page.soft("lava", [(0., 0x1A0B33), (1., 0x3B1048)], |_, y| y / high);
    // A display with more room gets larger ones.
    let large = (wide * high / (1280. * 360.)).sqrt().clamp(0.8, 1.7);
    let mut dice = Dice(5);
    let blobs: Vec<_> = (0..14)
        .map(|i| Blob {
            x: wide * (0.04 + 0.0695 * i as f32) + 30. * dice.next(),
            r: (32. + 42. * dice.next()) * large,
            turn: f64::from(38. + 34. * dice.next()) * f64::from(high / 360.).sqrt(),
            start: TAU * dice.next(),
        })
        .collect();
    let off = OFF / page.unit;
    let time = words(now, 142., wide * 0.86, off);
    let glow = Gradient::linear(
        [0., 0.],
        [0., high],
        [
            (0., hex(0xE8336D)),
            (0.5, hex(0xFF6A3D)),
            (1., hex(0xFFB53A)),
        ],
    );
    let life = page.slowly(20., move |pen, t| {
        let place = [
            wide / 2. + pen.drift(wide * 0.045, 295.),
            high * 0.51 + pen.drift(high * 0.035, 195.),
        ];
        let wax = wax(&blobs, t, page);
        let wax = wax
            .iter()
            .map(|rim| plain(&koi::rounded(&koi::rounded(rim)), off));
        let put = |[x, y]: &[f32; 2]| [x + place[0], y + place[1]];
        let time = time.iter().map(|rim| rim.iter().map(put).collect());
        let path = wax.chain(time).fold(Path::new(), Path::polygon);
        // What both cover belongs to neither, so the evening shows there.
        pen.shade_area(&Area::new(&path, FillRule::EvenOdd), &glow)
    });
    vec![back, life]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_drop_is_round_and_a_ring_has_two_rims() {
        let columns = 40;
        let field = |f: &dyn Fn(f32) -> bool| -> Vec<f32> {
            (0..columns * columns)
                .map(|n| {
                    let (x, y) = ((n % columns) as f32 - 20., (n / columns) as f32 - 20.);
                    if f(x.hypot(y)) { 2. } else { 0. }
                })
                .collect()
        };
        assert_eq!(rims(&field(&|r| r < 9.), columns, 1.).len(), 1);
        assert_eq!(rims(&field(&|r| r < 9. && r > 4.), columns, 1.).len(), 2);
        assert!(rims(&field(&|_| false), columns, 1.).is_empty());
    }
}
