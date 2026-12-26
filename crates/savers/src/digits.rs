//! Digits of our own, drawn along lines, so that they look alike on every system and can turn into
//! birds or wax.
use super::*;

type Points = Vec<[f32; 2]>;

/// How a line becomes a digit. Everything is a part of the height of the digits.
#[derive(Clone, Copy)]
pub struct Hand {
    /// How thick lines are that go down, and those that go across.
    pub down: f32,
    pub across: f32,
    pub gap: f32,
    /// How wide digits are. 1 is about 0.6 of their height.
    pub wide: f32,
    /// Lines end round, and not straight.
    pub round: bool,
}

/// How wide the lines of a digit are, and the lines. A digit is 100 high.
fn lines(c: char) -> (f32, &'static str) {
    match c {
        '0' => (
            60.,
            "M30 0C50 0 60 18 60 50C60 82 50 100 30 100C10 100 0 82 0 50C0 18 10 0 30 0Z",
        ),
        '1' => (30., "M0 22L28 0V100"),
        '2' => (
            58.,
            "M2 29C2 11 13 0 29 0C45 0 56 11 56 27C56 38 48 48 37 60L0 100H58",
        ),
        '3' => (
            58.,
            "M4 15C10 5 18 0 29 0C44 0 54 10 54 24C54 38 44 47 29 47H21\
             M29 47C46 47 58 57 58 73C58 89 46 100 29 100C16 100 6 94 1 83",
        ),
        '4' => (62., "M62 70H0L45 0V100"),
        '5' => (
            58.,
            "M52 0H11L6 46C12 39 20 36 29 36C46 36 58 49 58 68C58 87 46 100 28 100C15 100 6 94 1 84",
        ),
        '6' => (
            58.,
            "M50 9C45 3 38 0 30 0C10 0 0 20 0 56C0 84 11 100 29 100C46 100 58 87 58 68\
             C58 50 46 38 30 38C15 38 3 48 0 62",
        ),
        '7' => (56., "M0 0H56C40 28 26 60 20 100"),
        '8' => (
            58.,
            "M29 0C44 0 54 10 54 23C54 37 43 46 29 46C15 46 4 37 4 23C4 10 14 0 29 0Z\
             M29 46C46 46 58 57 58 73C58 89 46 100 29 100C12 100 0 89 0 73C0 57 12 46 29 46Z",
        ),
        '9' => (
            58.,
            "M8 91C13 97 20 100 28 100C48 100 58 80 58 44C58 16 47 0 29 0C12 0 0 13 0 32\
             C0 50 12 62 28 62C43 62 55 52 58 38",
        ),
        _ => (0., ""),
    }
}

/// The lines of a digit with a height of 1, and whether each goes all the way round.
fn points(c: char, wide: f32) -> Vec<(Points, bool)> {
    let small = |[x, y]: [f32; 2]| [x / 100. * wide, y / 100.];
    Path::from_svg(lines(c).1)
        .subpaths
        .into_iter()
        .map(|part| {
            let mut points: Points = part.points.into_iter().map(small).collect();
            points.dedup_by(|a, b| away(*a, *b) < 0.001);
            if part.closed && away(points[0], points[points.len() - 1]) < 0.001 {
                points.pop();
            }
            (points, part.closed)
        })
        .collect()
}

pub fn away(a: [f32; 2], b: [f32; 2]) -> f32 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

fn way(a: [f32; 2], b: [f32; 2]) -> [f32; 2] {
    let long = away(a, b).max(1e-6);
    [(b[0] - a[0]) / long, (b[1] - a[1]) / long]
}

impl Hand {
    /// Half the thickness of a line in this direction.
    fn half(self, way: [f32; 2]) -> f32 {
        (self.down - self.across).mul_add(way[1].abs().powf(1.4), self.across) * 0.5
    }

    /// Both edges of a line without corners.
    fn edges(self, points: &[[f32; 2]], closed: bool) -> [Points; 2] {
        let n = points.len();
        let mut edges = [Vec::with_capacity(n), Vec::with_capacity(n)];
        for (i, p) in points.iter().enumerate() {
            let (before, after) = if closed {
                (points[(i + n - 1) % n], points[(i + 1) % n])
            } else {
                (points[i.saturating_sub(1)], points[(i + 1).min(n - 1)])
            };
            let [x, y] = way(before, after);
            let half = self.half([x, y]);
            edges[0].push([p[0] - y * half, p[1] + x * half]);
            edges[1].push([p[0] + y * half, p[1] - x * half]);
        }
        edges
    }

    /// The outlines of a digit. All go round the same way, so that they become one where they
    /// meet.
    fn outlines(self, c: char) -> Vec<Points> {
        let knob = |[x, y]: [f32; 2], r: f32| -> Points {
            let corner = |k: u8| {
                let a = TAU * f32::from(k) / 28.;
                [x + r * a.cos(), y - r * a.sin()]
            };
            (0..28).map(corner).collect()
        };
        if c == ':' {
            let r = self.down.max(0.1) * 0.62;
            return vec![knob([0., 0.3], r), knob([0., 0.78], r)];
        }
        let mut all = Vec::new();
        for (points, closed) in points(c, self.wide) {
            if closed {
                let [left, mut right] = self.edges(&points, true);
                right.reverse();
                all.extend([left, right]);
                continue;
            }
            let last = points.len() - 1;
            let mut from = 0;
            for i in 1..=last {
                let into = way(points[i - 1], points[i]);
                let on = way(points[i], points[(i + 1).min(last)]);
                let sharp = into[0] * on[0] + into[1] * on[1] < 0.8;
                if i < last && !sharp {
                    continue;
                }
                let [mut left, mut right] = self.edges(&points[from..=i], false);
                // Where lines meet in a point, a thick one gets as thin as the other.
                for (at, end) in [(from, 0), (i, i - from)] {
                    if at > 0 && at < last {
                        let ways = [
                            way(points[at - 1], points[at]),
                            way(points[at], points[at + 1]),
                        ];
                        let [a, b] = ways.map(|w| self.half(w));
                        let back = ways[0][0] * ways[1][0] + ways[0][1] * ways[1][1] < -0.2;
                        let now = away(left[end], points[at]);
                        if back && now > a.min(b) {
                            let part = a.min(b) / now;
                            for edge in [&mut left[end], &mut right[end]] {
                                for (e, p) in edge.iter_mut().zip(points[at]) {
                                    *e = p + (*e - p) * part
                                }
                            }
                        }
                    }
                }
                let mut band = left;
                band.extend(right.into_iter().rev());
                all.push(band);
                if i < last {
                    all.push(knob(points[i], self.half(into).min(self.half(on))))
                } else if self.round {
                    all.push(knob(points[i], self.half(into)))
                }
                from = i
            }
            if self.round {
                all.push(knob(points[0], self.half(way(points[0], points[1]))))
            }
        }
        all
    }

    /// Where the lines of each letter begin, and how wide all are together.
    fn row(self, text: &str) -> (Vec<(char, f32)>, f32) {
        let mut x = 0.;
        let mut list = Vec::new();
        for c in text.chars() {
            list.push((c, x + self.down / 2.));
            x += lines(c).0 / 100. * self.wide + self.down + self.gap
        }
        (list, x - self.gap)
    }
}

/// A part of a line from one point to another, and half its thickness.
pub type Part = ([f32; 2], [f32; 2], f32);

/// The time in short lines, around the point 0. All lines are as thick as those that go down.
pub fn parts(text: &str, hand: Hand, high: f32, room: f32) -> Vec<Part> {
    let (row, wide) = hand.row(text);
    let high = high.min(room / wide);
    let half = hand.down / 2.;
    let mut all = Vec::new();
    for (c, left) in row {
        let put = |[x, y]: [f32; 2]| [(x + left - wide / 2.) * high, (y - 0.5) * high];
        if c == ':' {
            for y in [0.3, 0.78] {
                all.push((put([0., y]), put([0., y]), half * 1.2 * high))
            }
        }
        for (points, closed) in points(c, hand.wide) {
            let last = points.len() - usize::from(!closed);
            for i in 0..last {
                let next = points[(i + 1) % points.len()];
                all.push((put(points[i]), put(next), half * high))
            }
        }
    }
    all
}

/// The outlines of each letter in its place, around the middle of them all.
fn placed(text: &str, hand: Hand, high: f32, room: f32) -> Vec<Vec<Points>> {
    let (row, wide) = hand.row(text);
    let high = high.min(room / wide);
    row.into_iter()
        .map(|(c, left)| {
            let mut all = hand.outlines(c);
            for [x, y] in all.iter_mut().flatten() {
                *x = (*x + left - wide / 2.) * high;
                *y = (*y - 0.5) * high
            }
            all
        })
        .collect()
}

fn joined(outlines: impl IntoIterator<Item = Points>) -> Area {
    let path = outlines.into_iter().fold(Path::new(), Path::polygon);
    Area::new(&path, FillRule::NonZero)
}

/// The time around the point 0. Its lines are up to `high`, and it is no wider than `room`.
pub fn time(text: &str, hand: Hand, high: f32, room: f32) -> Area {
    joined(placed(text, hand, high, room).into_iter().flatten())
}

/// The same with each letter for itself.
pub fn letters(text: &str, hand: Hand, high: f32, room: f32) -> Vec<Area> {
    let all = placed(text, hand, high, room);
    all.into_iter().map(joined).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const HAND: Hand = Hand {
        down: 0.16,
        across: 0.12,
        gap: 0.12,
        wide: 1.,
        round: true,
    };

    #[test]
    fn digits_have_their_holes() {
        // In the middle of a 0 is nothing, and its left side is there.
        let zero = time("0", HAND, 100., 1000.);
        assert!(!zero.contains([0., 0.]) && zero.contains([-30., 0.]));
        // Where two lines of a digit cross is no hole.
        let four = time("4", HAND, 100., 1000.);
        assert!(four.contains([14., 20.]) && !four.contains([2., 5.]));
        for c in "0123456789:".chars() {
            let area = time(&c.to_string(), HAND, 100., 1000.);
            assert!(!area.is_empty(), "{c}");
        }
    }

    #[test]
    fn the_time_fits() {
        for text in ["20:48", "1:11", "00:00"] {
            let area = time(text, HAND, 200., 300.);
            let [left, top, right, low] = area.bounds().unwrap();
            assert!(right - left < 302. && low - top < 240., "{text}");
            assert!((left + right).abs() < 40., "{text} {left} {right}");
        }
    }
}
