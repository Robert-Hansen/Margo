//! How the value went since the widget first saw it, up to a day.
use super::*;
use margo_ui_kit::own::written;

const TIMES: f32 = 34.;
/// A graph shows at least so many seconds, so that two points do not fill it.
const LEAST: i64 = 1800;

/// The lowest and highest number, with some room around them.
pub fn ends(points: &[Point]) -> [f64; 2] {
    let numbers = points.iter().map(|p| p.number);
    let low = numbers.clone().fold(f64::INFINITY, f64::min);
    let high = numbers.fold(f64::NEG_INFINITY, f64::max);
    if low > high {
        return [0., 1.];
    }
    if low < high {
        return [low, high];
    }
    // A line that never moved goes through the middle.
    let room = (low.abs() * 0.1).max(1.);
    [low - room, high + room]
}

impl View<'_> {
    pub fn graph(&self, p: &mut Pen, [x, y, w, h]: [f32; 4], points: &[Point]) {
        let [low, high] = ends(points);
        let names = [written(high), written(low)];
        let scale = names.iter().map(|t| pen::width(t, 24.)).fold(0., f32::max);
        let scale = (scale + 16.).min(w * 0.3);
        let (gx, gw, gh) = (x + scale, w - scale, h - TIMES);
        if gw < 80. || gh < 50. {
            return;
        }
        if points.len() < 2 {
            let help = t!("own-graph-soon");
            let lines = (h / LINE).floor().max(1.) as usize;
            let size = fits(help, 28., w, lines, p.u);
            p.lines([x, y, w, LINE], help, size, dim(), lines);
            return;
        }
        let from = points[0].at.min(self.now - LEAST);
        let end = self.now.max(points[points.len() - 1].at);
        let across = |at: i64| (at - from) as f32 / (end - from) as f32 * gw;
        // The thick line must not leave the picture.
        let up = |n: f64| gh - 6. - ((n - low) / (high - low)) as f32 * (gh - 12.);
        let mut sketch = shapes::Sketch::new(p.u);
        for n in [low, high] {
            sketch.line(&[[0., up(n)], [gw, up(n)]], 2., ink(0.32))
        }
        let line: Vec<_> = points
            .iter()
            .map(|p| [across(p.at), up(p.number)])
            .collect();
        let mut under = line.clone();
        under.extend([[line[line.len() - 1][0], gh], [line[0][0], gh]]);
        let color = tint(self.s);
        sketch.fill(&under, color.alpha(0.26));
        sketch.line(&line, 5., color);
        let area = p.area(gx, y, gw, gh).label(t!("own-graph"));
        p.add(area.child(sketch.finish(gw, gh)));
        for (name, n) in names.iter().zip([high, low]) {
            let top = (y + up(n) - 15.).clamp(y, y + gh - 30.);
            p.right([x, top, scale - 12., 30.], name, 24., dim())
        }
        let (top, wide) = (y + gh + 4., 90.);
        p.text([gx, top, wide, TIMES - 4.], &clock(from), 24., dim());
        p.right(
            [gx + gw - wide, top, wide, TIMES - 4.],
            &clock(end),
            24.,
            dim(),
        )
    }
}
