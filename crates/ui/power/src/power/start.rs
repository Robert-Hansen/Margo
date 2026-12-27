//! Something to start, the best time for it, and the button that reminds of it.
use super::*;

/// Below this height all buttons are in one row.
const ROW: f32 = 340.;
const SPACE: f32 = 12.;

/// How wide a button is where all of them are in one row.
pub fn button(w: f32) -> f32 {
    (w - SPACE * JOBS as f32) / (JOBS + 1) as f32
}

/// Such as 2 hours, or 1 h 45 min.
fn long(minutes: u32) -> String {
    let (hours, minutes) = (minutes / 60, minutes % 60);
    match (hours, minutes) {
        (0, _) => t!("common-minutes", count = minutes),
        (_, 0) => t!("common-hours", count = hours),
        _ => t!("common-hours-minutes", hours = hours, minutes = minutes),
    }
}

impl View<'_> {
    pub fn start(
        &self,
        p: &mut Pen,
        [x, y, w, h]: [f32; 4],
        prices: &Prices,
        advice: Option<&Advice>,
    ) {
        let low = h < ROW;
        let bw = if low {
            button(w)
        } else {
            (w - SPACE * (JOBS - 1) as f32) / JOBS as f32
        };
        let place = |i: usize| x + i as f32 * (bw + SPACE);
        for (i, name) in NAMES.iter().enumerate() {
            self.job(p, [place(i), y, bw, BUTTON], i, name)
        }
        let later = advice.is_some_and(|a| a.at > self.now);
        let on = self.state.reminder().is_some();
        if later || on {
            let area = if low {
                [place(JOBS), y, bw, BUTTON]
            } else {
                [x, y + h - BUTTON, w, BUTTON]
            };
            self.remind(p, area, low, on, advice)
        }
        let mut top = y + BUTTON + 14.;
        let end = if low { y + h } else { y + h - BUTTON - 10. };
        if !low {
            let job = self.state.kept().jobs[self.state.job()];
            let name = NAMES[self.state.job()];
            let text = t!("power-job-long", job = name, long = long(job.minutes));
            p.fit([x, top, w, LINE], &text, 28., dim());
            top += LINE
        }
        let Some(advice) = advice else {
            let lines = ((end - top) / 30.).floor().max(1.) as usize;
            let text = t!("power-too-long");
            let size = fits(text, 28., w, lines, p.u);
            p.lines([x, top, w, 34.], text, size, ink(1.), lines);
            return;
        };
        let best = tint(self.s);
        let (title, about) = if later {
            let less = || t!("power-less", sum = prices.money.sum(advice.less));
            let about = if on && low {
                self.told(advice)
            } else if advice.less > 0. {
                less()
            } else {
                String::new()
            };
            (self.when(advice), about)
        } else {
            let about = t!("power-best-now").to_owned();
            (t!("power-start-now").to_owned(), about)
        };
        let title = Lines::new(p, &title, if low { 40. } else { 50. }, w);
        title.draw(p, [x, top, w], best);
        top += title.high;
        let lines = ((end - top) / 30.).floor().max(1.) as usize;
        let size = fits(&about, 28., w, lines, p.u);
        p.lines([x, top, w, 34.], &about, size, ink(1.), lines);
    }

    fn when(&self, advice: &Advice) -> String {
        let zone = self.state.zone();
        let day = day(advice.at, self.now, zone).name();
        t!("power-start", day = day, time = clock(advice.at, zone))
    }

    fn told(&self, advice: &Advice) -> String {
        let zone = self.state.zone();
        let day = day(advice.at, self.now, zone).name();
        t!("power-reminds", day = day, time = clock(advice.at, zone))
    }

    /// Chooses what to start.
    fn job(&self, p: &mut Pen, [x, y, w, h]: [f32; 4], i: usize, name: &str) {
        let on = self.state.job() == i;
        let fill = if on { tint(self.s) } else { ink(0.32) };
        let color = if on { pen::over(fill) } else { ink(1.) };
        let icon = 42.;
        let mut inside = Pen::part(p, w, h);
        inside.symbol([(w - icon) / 2., (h - icon) / 2.], icon, name, color);
        let face = p
            .area(x, y, w, h)
            .radius(24. * p.u)
            .fill(fill)
            .label(t!("power-job", job = name))
            .child(inside.done());
        p.add(if self.still {
            face
        } else {
            let touch = move |s: &mut Deck| s.power.lock().unwrap().keep(|kept| kept.job = i);
            gesture(face, p.u, touch).key(format!("power-job-{i}-{}", self.id))
        })
    }

    /// Asks Margo to tell when it is time, or takes that back.
    fn remind(&self, p: &mut Pen, area: [f32; 4], small: bool, on: bool, advice: Option<&Advice>) {
        let name = match advice.filter(|_| on) {
            Some(advice) => self.told(advice),
            None => t!("power-remind").into(),
        };
        let face = remind::button(p, area, small, on, &name);
        p.add(if self.still {
            face
        } else {
            let touch = |s: &mut Deck| s.power.lock().unwrap().toggle(now());
            gesture(face, p.u, touch).key(format!("power-remind-{}", self.id))
        })
    }
}
