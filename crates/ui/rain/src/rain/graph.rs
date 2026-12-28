//! How hard it rains in the next two hours.
use super::*;

/// Millimetres an hour of light rain, of heavy rain, and at the top of the graph.
const LIGHT: f32 = 1.;
const HEAVY: f32 = 7.6;
const TOP: f32 = 10.;
/// From one point of the line to the next, in seconds.
const STEP: usize = 120;
const HEAD: f32 = 44.;
const TIMES: f32 = 36.;

impl View<'_> {
    pub fn graph(&self, p: &mut Pen, [x, y, w, h]: [f32; 4], rain: &Rain, place: &str) {
        p.fit([x, y, w, HEAD - 8.], place, 28., dim());
        // The words beside the lines stand on them, not on the graph.
        let words = [t!("weather-rain-light"), t!("weather-rain-heavy")];
        let beside = words.map(|t| pen::width(t, 22.)).into_iter();
        let beside = beside.fold(0., f32::max) + 14.;
        let (gx, gy) = (x, y + HEAD);
        let (gw, gh) = (w - beside, h - HEAD - TIMES);
        if gw < 60. || gh < 40. {
            return;
        }
        let end = rain.end().min(self.now + AHEAD);
        let most = (self.now..end).step_by(STEP).map(|t| rain.at(t));
        let most = most.fold(TOP, f32::max);
        // Light rain would hardly be seen beside heavy rain, so it is drawn higher.
        let up = |mm: f32| gh - 2. - (gh - 6.) * (mm.max(0.) / most).sqrt();
        let across = |at: i64| (at - self.now) as f32 / AHEAD as f32 * gw;
        let u = p.u;
        let scaled = |all: Vec<[f32; 2]>| -> Vec<[f32; 2]> {
            all.into_iter().map(|at| at.map(|v| v * u)).collect()
        };
        let mut shape = Shape::new();
        for mm in [0., LIGHT, HEAVY] {
            let line = scaled(vec![[0., up(mm)], [gw, up(mm)]]);
            let color = ink(1.).alpha(if mm > 0. { 0.22 } else { 0.4 });
            shape = shape.stroke_with(line, false, 2. * u, LineCap::Round, color)
        }
        let times = (self.now..end).step_by(STEP).chain([end]);
        let line: Vec<_> = times.map(|t| [across(t), up(rain.at(t))]).collect();
        let last = line.last().map_or(0., |at| at[0]);
        let color = tint(self.s);
        if line.iter().any(|at| at[1] < up(DRY)) {
            let mut under = line.clone();
            under.extend([[last, gh - 2.], [0., gh - 2.]]);
            shape = shape.fill(scaled(under), color.alpha(0.36)).stroke_with(
                scaled(line),
                false,
                5. * u,
                LineCap::Round,
                color,
            )
        }
        let area = p.area(gx, gy, gw, gh).label(t!("weather-rain-graph"));
        p.add(area.child(canvas(shape).size(gw * u, gh * u)));
        for (word, mm) in words.into_iter().zip([LIGHT, HEAVY]) {
            let area = [gx + gw + 10., gy + up(mm) - 16., beside - 10., 32.];
            p.text(area, word, 22., dim())
        }
        // Where four do not fit beside each other, every second one.
        let room = pen::width("00:00", 24.) + 14.;
        let every = if gw / 4. >= room { 1 } else { 2 };
        for i in (0..4).step_by(every) {
            let at = self.now + i * AHEAD / 4;
            let area = [
                gx + across(at),
                y + h - TIMES + 4.,
                gw / 4. * every as f32,
                TIMES - 4.,
            ];
            p.text(area, &clock(at), 24., dim())
        }
    }
}
