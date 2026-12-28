//! The gear, how fast it goes, and how fast the engine turns.
use super::*;

/// From this part of the most revs on, it is time for the next gear.
const SHIFT: f32 = 0.93;

fn gear(gear: i8) -> String {
    match gear {
        ..0 => "R".into(),
        0 => "N".into(),
        gear => gear.to_string(),
    }
}

impl View<'_> {
    pub fn car(&self, p: &mut Pen, [x, y, w, h]: [f32; 4]) {
        let race = self.race;
        let part = race.revs as f32 / race.most_revs.max(1) as f32;
        let part = part.clamp(0., 1.);
        let bar = (h * 0.07).clamp(16., 30.);
        let foot = bar + 46.;
        let high = h - foot - 10.;
        let wide = w * 0.42;
        let size = (high * 0.86).min(wide * 1.3).max(40.);
        let shift = part >= SHIFT;
        let color = if shift { red() } else { ink(1.) };
        p.middle([x, y, wide, high], &gear(race.gear), size, color);
        let (speed, unit) = if self.state.kept().miles {
            (race.speed as f32 * 0.621371, "mph")
        } else {
            (race.speed as f32, t!("weather-unit-kmh"))
        };
        let (left, room) = (x + wide + 8., w - wide - 12.);
        let size = fits("000", (high * 0.42).min(110.), room, 1, p.u);
        let top = y + (high - size * 1.15 - 40.) / 2.;
        let speed = format!("{speed:.0}");
        p.fit([left, top, room, size * 1.15], &speed, size, ink(1.));
        p.fit([left, top + size * 1.15, room, 40.], unit, 30., dim());
        let top = y + h - foot;
        let room = w - 8.;
        p.fill([x + 4., top, room, bar], bar / 2., ink(0.32));
        if part > 0.02 {
            let color = if shift { red() } else { tint(self.s) };
            p.fill([x + 4., top, room * part, bar], bar / 2., color)
        }
        let revs = t!("race-revs", revs = race.revs);
        p.fit([x + 4., top + bar + 6., room, 40.], &revs, 28., dim())
    }
}
