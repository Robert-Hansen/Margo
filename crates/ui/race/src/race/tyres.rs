//! How hot the tyres are, and how much is left of them.
use super::*;

const SPACE: f32 = 12.;

pub fn wheel(i: usize) -> &'static str {
    [
        t!("race-front-left"),
        t!("race-front-right"),
        t!("race-rear-left"),
        t!("race-rear-right"),
    ][i]
}

impl View<'_> {
    fn hot(&self, heat: u8) -> bool {
        heat >= self.state.kept().hot
    }

    /// What is wrong with them, or their name.
    pub fn tyres_title(&self) -> String {
        let heat = self.race.heat.unwrap_or_default();
        let hot: Vec<usize> = (0..WHEELS).filter(|i| self.hot(heat[*i])).collect();
        match hot[..] {
            [] => t!("race-tyres").into(),
            [one] => t!("race-hot-one", wheel = wheel(one)),
            _ => t!("race-hot-more", count = hot.len()),
        }
    }

    /// `beside` says that the lap and the car stand beside it.
    pub fn tyres(&self, p: &mut Pen, [x, y, w, h]: [f32; 4], beside: bool) {
        let more = self.state.tyres;
        let title = self.tyres_title();
        let foot = if h >= 300. { 56. } else { 0. };
        let head = if h >= 220. { 46. } else { 0. };
        if head > 0. {
            p.fit([x + 4., y, w - 8., 40.], &title, 31., ink(1.))
        }
        let (cw, ch) = ((w - SPACE) / 2., (h - head - foot - SPACE) / 2.);
        for i in 0..WHEELS {
            let left = x + (i % 2) as f32 * (cw + SPACE);
            let top = y + head + (i / 2) as f32 * (ch + SPACE);
            self.tyre(p, [left, top, cw, ch], i, more)
        }
        if foot == 0. {
            return;
        }
        let top = y + h - foot + 12.;
        if beside && !more {
            let mut half = |i: f32, name: &str, value: String| {
                let left = x + 4. + i * (cw + SPACE);
                p.fit([left, top, cw * 0.42, 44.], name, 28., dim());
                let left = left + cw * 0.44;
                p.right([left, top, cw * 0.56 - 12., 44.], &value, 30., ink(1.))
            };
            half(0., t!("race-fuel"), self.fuel());
            if self.race.others {
                half(1., t!("race-place"), self.place())
            }
        } else if let Some(laps) = self.race.life {
            let text = t!("race-life", laps = laps);
            p.fit([x + 4., top, w - 8., 44.], &text, 30., ink(1.))
        }
    }

    fn tyre(&self, p: &mut Pen, [x, y, w, h]: [f32; 4], i: usize, more: bool) {
        let heat = self.race.heat.map(|heat| heat[i]);
        let hot = heat.is_some_and(|heat| self.hot(heat));
        let fill = if hot { red() } else { ink(0.32) };
        let (strong, weak) = if hot {
            (pen::over(fill), pen::over(fill))
        } else {
            (ink(1.), dim())
        };
        p.fill([x, y, w, h], 20., fill);
        let degrees = heat.map_or("–".into(), |heat| format!("{heat}°"));
        let left = self.race.wear.filter(|_| more).map(|wear| {
            let left = (100. - wear[i]).clamp(0., 100.);
            let text = t!("race-left", left = format!("{left:.0}"));
            // The smallest ones have no room for the word.
            let room = if h < 104. { w * 0.6 - 20. } else { w - 32. };
            let long = pen::width(&text, 20. * p.u) > room * p.u;
            if long { format!("{left:.0}%") } else { text }
        });
        let (x, w) = (x + 16., w - 32.);
        // Beside each other while there is no room below.
        if h < 104. {
            let size = (h * 0.6).min(40.);
            p.fit([x, y, w * 0.38, h], &degrees, size, strong);
            let text = left.as_deref().unwrap_or(wheel(i));
            return p.right([x + w * 0.4, y, w * 0.6, h], text, 25., weak);
        }
        let size = (h * 0.42).min(68.);
        let lines = if left.is_some() && h >= 136. { 2. } else { 1. };
        let top = y + (h - size * 1.15 - lines * 32.) / 2.;
        p.fit([x, top, w, size * 1.15], &degrees, size, strong);
        let mut top = top + size * 1.15;
        if lines == 2. || left.is_none() {
            p.fit([x, top, w, 32.], wheel(i), 26., weak);
            top += 32.
        }
        if let Some(left) = left {
            p.fit([x, top, w, 32.], &left, 26., weak)
        }
    }
}
