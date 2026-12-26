//! A check mark that draws itself: the circle closes, then the tick follows.
use super::*;

pub const DRAWN: f32 = 0.62;
pub const TAKEN: f32 = 0.2;

/// The circle in front of something that can be done. It draws itself when that is done.
pub fn tick(key: &str, done: bool, size: f32, line: Color, full: Color) -> El {
    let end = if done { DRAWN } else { TAKEN };
    let t = since(key, done).filter(|t| *t < end).unwrap_or(end);
    drawing(t, done, size, line, full)
}

/// The check mark of a message that came `at`.
pub fn ticked(at: Instant, size: f32, c: Color) -> El {
    let t = if motion::lively() {
        posed().unwrap_or_else(|| at.elapsed().as_secs_f32())
    } else {
        DRAWN
    };
    drawing(t.min(DRAWN), true, size, c.alpha(0.25), c)
}

pub fn drawing(t: f32, done: bool, size: f32, line: Color, full: Color) -> El {
    let end = if done { DRAWN } else { TAKEN };
    if t >= end {
        let level = if done { 1. } else { 0. };
        return canvas(mark(Shape::new(), size, level, level, line, full)).size(size, size);
    }
    let time = clock(t);
    el().size(size, size).child(motion::brief(move |_, shape| {
        let t = time();
        let (ring, tick) = if done {
            (ease(t / 0.36), ease((t - 0.3) / 0.3))
        } else {
            let left = 1. - ease(t / TAKEN);
            (left, left)
        };
        (mark(shape, size, ring, tick, line, full), t < end)
    }))
}

pub fn mark(shape: Shape, size: f32, ring: f32, tick: f32, line: Color, full: Color) -> Shape {
    let width = size * 0.085;
    let r = (size - width) / 2.;
    let round = |part: f32| -> Vec<[f32; 2]> {
        let count = (part * 48.).ceil().max(1.) as usize;
        (0..=count)
            .map(|i| {
                let a = PI * (2. * part * i as f32 / count as f32 - 0.5);
                [size / 2. + r * a.cos(), size / 2. + r * a.sin()]
            })
            .collect()
    };
    let mut shape = if ring < 1. {
        shape.stroke_with(round(1.), false, width, LineCap::Round, line)
    } else {
        shape
    };
    if ring > 0. {
        shape = shape.stroke_with(round(ring), false, width, LineCap::Round, full)
    }
    if tick > 0. {
        let path = cut(&[[0.29, 0.52], [0.44, 0.67], [0.72, 0.36]], tick);
        let path: Vec<_> = path.into_iter().map(|p| p.map(|v| v * size)).collect();
        shape = shape.stroke_with(path, false, width * 1.15, LineCap::Round, full)
    }
    shape
}

/// The first `part` of a line.
pub fn cut(points: &[[f32; 2]], part: f32) -> Vec<[f32; 2]> {
    let long = |a: [f32; 2], b: [f32; 2]| (b[0] - a[0]).hypot(b[1] - a[1]);
    let whole: f32 = points.windows(2).map(|p| long(p[0], p[1])).sum();
    let mut left = whole * part.clamp(0., 1.);
    let mut path = vec![points[0]];
    for p in points.windows(2) {
        let far = long(p[0], p[1]);
        let k = (left / far).min(1.);
        path.push([0, 1].map(|i| p[0][i] + (p[1][i] - p[0][i]) * k));
        left -= far;
        if left <= 0. {
            break;
        }
    }
    path
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_is_drawn_from_its_start() {
        let line = [[0., 0.], [1., 0.], [1., 1.]];
        assert_eq!(cut(&line, 0.25), [[0., 0.], [0.5, 0.]]);
        assert_eq!(cut(&line, 0.75), [[0., 0.], [1., 0.], [1., 0.5]]);
        assert_eq!(cut(&line, 1.), line);
    }
}
