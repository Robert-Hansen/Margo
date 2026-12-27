//! How long the server took in each minute of the last hour, and how much of that was the way to
//! the provider.
use super::*;
use margo_ui_kit::lag::{HOUR, MINUTES};

const TIMES: f32 = 34.;
const KEY: f32 = 40.;
const SCALE: f32 = 96.;

/// The top of the scale, so that its half is a round number too.
pub fn top(most: f32) -> f32 {
    let steps = [20., 50., 100., 200., 400., 600., 1000.];
    let fits = steps.into_iter().find(|step| *step >= most);
    fits.unwrap_or_else(|| (most / 1000.).ceil() * 1000.)
}

/// The part of the time that is spent before the server.
fn near() -> Color {
    ink(0.55)
}

impl View<'_> {
    pub fn hour(&self, p: &mut Pen, [x, y, w, h]: [f32; 4]) {
        let minutes = self.state.minutes(self.now);
        let slow = self.state.kept().slow as f32;
        let took = minutes.iter().flatten().flat_map(|m| m.took);
        let most = top(took.flatten().fold(0., f32::max));
        let (left, room) = (x + SCALE, w - SCALE);
        let (up, high) = (y + 12., h - KEY - TIMES - 12.);
        if high < 40. {
            return;
        }
        let zero = up + high;
        for part in [0., 0.5, 1.] {
            let level = zero - high * part;
            p.fill([left, level - 1., room, 2.], 1., ink(0.32));
            let text = format!("{:.0}", most * part);
            p.right([x, level - 15., SCALE - 14., 30.], &text, 24., dim())
        }
        let picture = p.area(left, up, room, high).label(t!("lag-graph"));
        p.add(picture);
        let each = room / MINUTES as f32;
        let gap = (each * 0.2).clamp(1.5, 5.);
        for (i, minute) in minutes.iter().enumerate() {
            let Some(minute) = minute else {
                continue;
            };
            let at = left + i as f32 * each + gap / 2.;
            let mut bar = |took: f32, c: Color| {
                let tall = (high * took / most).max(3.);
                p.fill([at, zero - tall, each - gap, tall], 4., c)
            };
            let Some(took) = minute.took[SERVER] else {
                // Nothing came back at all.
                bar(most, red());
                continue;
            };
            let bad = minute.lost || took > slow;
            bar(took, if bad { red() } else { tint(self.s) });
            if let Some(before) = minute.took[MIDDLE] {
                bar(before.min(took), near())
            }
        }
        self.times(p, [left, zero + 4., room, TIMES - 4.]);
        self.key(p, [x, y + h - KEY + 6., w, KEY - 6.])
    }

    /// The clock below the bars.
    fn times(&self, p: &mut Pen, [x, y, w, h]: [f32; 4]) {
        let parts = if w < 500. { 2 } else { 4 };
        let wide = 90.;
        for i in 0..=parts {
            let at = self.now - HOUR + HOUR * i / parts;
            let at = chrono::DateTime::from_timestamp(at, 0).unwrap_or_default();
            let at = at.with_timezone(&chrono::Local).format("%H:%M").to_string();
            let middle = x + w * i as f32 / parts as f32;
            // The last one ends where the bars do.
            let left = (middle - wide / 2.).clamp(x, x + w - wide);
            if i == 0 {
                p.text([left, y, wide, h], &at, 24., dim())
            } else if i == parts {
                p.right([left, y, wide, h], &at, 24., dim())
            } else {
                p.middle([left, y, wide, h], &at, 24., dim())
            }
        }
    }

    /// What the colours mean.
    fn key(&self, p: &mut Pen, [x, y, w, h]: [f32; 4]) {
        let middle = if self.state.way().vpn {
            t!("lag-until-vpn")
        } else {
            t!("lag-until-provider")
        };
        let bad = t!("lag-slow-or-lost");
        let server = self.server();
        let all = [
            (near(), middle),
            (tint(self.s), server.as_str()),
            (red(), bad),
        ];
        let each = w / all.len() as f32;
        for (i, (color, text)) in all.into_iter().enumerate() {
            let left = x + i as f32 * each;
            p.fill([left, y + h / 2. - 9., 18., 18.], 5., color);
            p.fit([left + 28., y, each - 40., h], text, 25., dim())
        }
    }
}
