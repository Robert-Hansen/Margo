//! The price of each hour that is known, from this one on.
use super::*;
use chrono::Timelike;
use margo_ui_kit::power::{Zone, average};

const HOUR: i64 = 3600;
/// Nobody plans further ahead than this.
const AHEAD: i64 = 36 * HOUR;
const HEAD: f32 = 46.;
const TIMES: f32 = 38.;
/// The least room for a bar of an hour or more, and for a shorter one.
const BAR: f32 = 11.;
const SHORT: f32 = 24.;

/// One price, or None where it is not known.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Bar {
    pub at: i64,
    pub until: i64,
    pub price: Option<f64>,
}

/// The bars from this hour on, as short as there is room for.
pub fn bars(slots: &[Slot], now: i64, zone: Zone, w: f32) -> Vec<Bar> {
    let here = local(now, zone);
    let start = now - i64::from(here.minute() * 60 + here.second());
    let ends = slots.last().map_or(start, |s| s.until).min(start + AHEAD);
    let least = slots.iter().map(|s| s.until - s.at).min().unwrap_or(HOUR);
    let steps = [15, 30, 60, 120, 180].map(|minutes| minutes * 60);
    let fits = |step: &i64| {
        let each = w * *step as f32 / (ends - start).max(1) as f32;
        *step >= least && each >= if *step < HOUR { SHORT } else { BAR }
    };
    let step = steps.into_iter().find(fits).unwrap_or(steps[4]);
    let one = |at: i64| {
        let until = (at + step).min(ends);
        Bar {
            at,
            until,
            price: average(slots, at, until),
        }
    };
    (start..ends).step_by(step as usize).map(one).collect()
}

/// How far the prices are known.
pub fn until(end: i64, now: i64, zone: Zone) -> String {
    let time = clock(end, zone);
    if time == "00:00" {
        t!("power-until-midnight", day = day(end - 1, now, zone).name())
    } else {
        t!("power-until", day = day(end, now, zone).name(), time = time)
    }
}

impl View<'_> {
    pub fn bars(
        &self,
        p: &mut Pen,
        [x, y, w, h]: [f32; 4],
        prices: &Prices,
        advice: Option<&Advice>,
    ) {
        let zone = self.state.zone();
        let bars = bars(&prices.slots, self.now, zone, w);
        let Some(last) = bars.last() else {
            return;
        };
        let title = until(last.until, self.now, zone);
        let unit = prices.money.unit();
        let about = t!("power-adds-unit", unit = unit, adds = adds(prices.adds));
        let wide = pen::width(&title, 32.) + pen::width(&about, 25.) + 30.;
        let head = if wide <= w {
            let about_w = pen::width(&about, 25.) + 4.;
            p.fit([x, y, w - about_w - 20., HEAD - 6.], &title, 32., ink(1.));
            p.right([x + w - about_w, y, about_w, HEAD - 6.], &about, 25., dim());
            HEAD
        } else {
            let title = Lines::new(p, &title, 32., w);
            let about = Lines::new(p, &about, 25., w);
            title.draw(p, [x, y, w], ink(1.));
            about.draw(p, [x, y + title.high, w], dim());
            title.high + about.high + 6.
        };
        let (top, high) = (y + head + 6., h - head - 6. - TIMES);
        if high < 30. {
            return;
        }
        let known = || bars.iter().filter_map(|b| b.price);
        let most = known().fold(0., f64::max);
        let least = known().fold(0., f64::min);
        let way = (most - least).max(1e-9);
        // Prices below zero hang from the line of zero.
        let zero = top + high * (most / way) as f32;
        let each = w / bars.len() as f32;
        let gap = (each * 0.18).clamp(2., 8.);
        let picture = p.area(x, top, w, high).label(t!("power-graph"));
        p.add(picture);
        for (i, bar) in bars.iter().enumerate() {
            let Some(price) = bar.price else {
                continue;
            };
            let best = advice.is_some_and(|a| {
                let over = a.until.min(bar.until) - a.at.max(bar.at);
                over * 2 >= bar.until - bar.at
            });
            let color = if bar.at <= self.now && self.now < bar.until {
                ink(1.)
            } else if best {
                tint(self.s)
            } else {
                ink(0.55)
            };
            let tall = (high * (price.abs() / way) as f32).max(4.);
            let from = if price < 0. { zero } else { zero - tall };
            let left = x + i as f32 * each + gap / 2.;
            p.fill([left, from, each - gap, tall], 6., color)
        }
        if least < 0. {
            p.fill([x, zero - 1., w, 2.], 1., ink(0.8))
        }
        self.times(p, [x, y + h - TIMES + 6., w, TIMES - 6.], &bars)
    }

    /// The hours below the bars, as many as there is room for.
    fn times(&self, p: &mut Pen, [x, y, w, h]: [f32; 4], bars: &[Bar]) {
        let zone = self.state.zone();
        let (start, end) = (bars[0].at, bars[bars.len() - 1].until);
        let size = 25.;
        let room = pen::width("00", size) + 26.;
        let hour = w * HOUR as f32 / (end - start) as f32;
        let every = [2, 3, 4, 6, 8, 12]
            .into_iter()
            .find(|n| hour * *n as f32 >= room);
        let every = every.unwrap_or(24) * HOUR;
        let each = w / bars.len() as f32;
        for (i, bar) in bars.iter().enumerate() {
            if (bar.at - start) % every != 0 {
                continue;
            }
            let middle = x + (i as f32 + 0.5) * each;
            let text = local(bar.at, zone).format("%H").to_string();
            p.middle([middle - room / 2., y, room, h], &text, size, dim())
        }
    }
}
