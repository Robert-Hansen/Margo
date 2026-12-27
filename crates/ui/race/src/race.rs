//! The lap, the car, and its tyres, while a racing game runs.
mod car;
mod samples;
mod settings;
#[cfg(test)]
mod tests;
mod tyres;

pub use samples::*;
pub use settings::settings;

use super::*;
use margo_ui_kit::race::{Mode, Race, State, WHEELS};
use pen::{Pen, fits};
use sheet::{dim, green, red};

/// Where the lap, the car and the tyres lie side by side, and where two of them do.
const WIDE: f32 = 1300.;
const PAIR: f32 = 760.;
/// From this height on, two of them lie on top of each other.
const HIGH: f32 = 470.;
const GAP: f32 = 24.;
const LINE: f32 = 42.;
/// How often the display looks for news, in milliseconds. Numbers cannot be read any faster.
const PACE: u8 = 100;

fn here(s: &Deck) -> bool {
    let page = s.layouts.get(s.page);
    page.is_some_and(|page| layout::seen(page).any(|r| r.kind == kinds::RACE))
}

/// Look once a second, on the controller. `visible` says whether its window can be seen.
pub fn watch(s: &mut Deck, visible: bool) {
    if s.access.viewer || s.race.lock().unwrap().posed {
        return;
    }
    let seen = here(s) && (visible || s.active && !s.strip.still());
    margo_ui_kit::race::watch(&s.race, seen)
}

/// How soon the display should look again. Zero leaves it to the update each second.
pub fn frame_delay(s: &Deck) -> u8 {
    let driving = || {
        let state = s.race.lock().unwrap();
        !state.posed && state.mode() == Mode::Driving
    };
    if here(s) && driving() { PACE } else { 0 }
}

/// Such as 1:12.406.
fn clock(ms: u32) -> String {
    let (seconds, rest) = (ms / 1000, ms % 1000);
    format!("{}:{:02}.{rest:03}", seconds / 60, seconds % 60)
}

/// Such as −0.284, with the sign that is as wide as the other one.
fn apart(ms: f32) -> String {
    let sign = if ms < 0. { '−' } else { '+' };
    format!("{sign}{:.3}", ms.abs() / 1000.)
}

/// The widget while it is drawn.
struct View<'a> {
    s: &'a Deck,
    state: &'a State,
    race: &'a Race,
    mode: Mode,
    id: u64,
    /// A picture of the widget, which nobody can touch.
    still: bool,
}

pub fn draw(s: &Deck, item: layout::Widget, w: f32, h: f32, preview: bool) -> El {
    let state = s.race.lock().unwrap();
    let sample;
    // In the library it shows what it is for, even when no game runs.
    let state = if preview && item.id == 0 && state.mode() != Mode::Driving {
        sample = State::sample();
        &sample
    } else {
        &*state
    };
    let v = View {
        s,
        state,
        race: state.race(),
        mode: state.mode(),
        id: item.id,
        still: preview || s.access.viewer,
    };
    let mut p = Pen::new(item, w, h, [300., 200.], 1.25);
    v.all(&mut p);
    p.done()
}

impl View<'_> {
    fn all(&self, p: &mut Pen) {
        let (w, h) = (p.w, p.h);
        let tyres = self.state.tyres;
        if matches!(self.mode, Mode::Waiting | Mode::Taken) {
            return self.waiting(p);
        }
        if w >= WIDE {
            let lap = w * 0.29;
            let car = if tyres { w * 0.24 } else { w * 0.35 };
            let left = lap + car + 2. * GAP;
            self.lap(p, [4., 0., lap - 4., h], false);
            self.car(p, [lap + GAP, 0., car, h]);
            self.touch(p, [left, 0., w - left, h]);
            return self.tyres(p, [left, 0., w - left, h], true);
        }
        // The other one takes its place after a touch.
        let second = |p: &mut Pen, area: [f32; 4]| {
            self.touch(p, area);
            if tyres {
                self.tyres(p, area, false)
            } else {
                self.car(p, area)
            }
        };
        if w >= PAIR {
            let lap = w * 0.46;
            self.lap(p, [4., 0., lap - 4., h], true);
            return second(p, [lap + GAP, 0., w - lap - GAP, h]);
        }
        if h >= HIGH {
            let top = h * 0.52;
            self.lap(p, [4., 0., w - 8., top - GAP / 2.], true);
            return second(p, [0., top + GAP / 2., w, h - top - GAP / 2.]);
        }
        let all = [0., 0., w, h];
        self.touch(p, all);
        if tyres {
            self.tyres(p, all, false)
        } else {
            self.lap(p, [4., 0., w - 8., h], true)
        }
    }

    /// Changes between the car and its tyres.
    fn touch(&self, p: &mut Pen, [x, y, w, h]: [f32; 4]) {
        if self.still {
            return;
        }
        let name = if self.state.tyres {
            t!("race-show-car")
        } else {
            t!("race-show-tyres")
        };
        let area = p.area(x, y, w, h).radius(24. * p.u).label(name.to_owned());
        let turn = |s: &mut Deck| {
            let mut state = s.race.lock().unwrap();
            state.tyres = !state.tyres
        };
        p.add(gesture(area, p.u, turn).key(format!("race-tyres-{}", self.id)))
    }

    /// What to do until a game tells something.
    fn waiting(&self, p: &mut Pen) {
        let kept = self.state.kept();
        // Ports have no dots between their digits.
        let port = kept.port.to_string();
        let (title, about) = match self.mode {
            Mode::Taken => (t!("race-taken"), t!("race-taken-about", port = port)),
            _ if kept.away => (t!("race-none"), t!("race-none-away", port = port)),
            _ => (t!("race-none"), t!("race-none-about", port = port)),
        };
        let (w, h) = ((p.w - 8.).min(1100.), p.h);
        let big = fits(title, (h * 0.2).clamp(44., 68.), w, 1, p.u);
        let room = h - big * 1.3;
        let lines = ((room / 34.).floor().max(1.) as usize).min(6);
        let size = fits(&about, 32., w, lines, p.u);
        let tall = big * 1.3 + size * lines as f32;
        let top = if h > HIGH { (h - tall) / 2. } else { 0. };
        p.fit([4., top, w, big * 1.2], title, big, ink(1.));
        p.lines([4., top + big * 1.3, w, 36.], &about, size, dim(), lines);
    }

    /// Which lap it is.
    fn number(&self) -> String {
        let lap = self.race.lap.number;
        let lap = match self.race.laps {
            Some(all) => t!("race-lap-of", lap = lap, all = all),
            None => t!("race-lap", lap = lap),
        };
        if self.mode == Mode::Paused {
            format!("{} · {lap}", t!("common-paused"))
        } else {
            lap
        }
    }

    /// How it goes, with the times below. `more` adds what stands elsewhere when there is room.
    fn lap(&self, p: &mut Pen, [x, y, w, h]: [f32; 4], more: bool) {
        let race = self.race;
        let mut top = y;
        p.fit([x, top, w, LINE], &self.number(), 34., dim());
        top += LINE + 2.;
        let behind = race.behind();
        let (text, color) = match behind {
            // Not the accent, which is red in some themes.
            Some(ms) if ms < 0. => (apart(ms), green()),
            Some(ms) => (apart(ms), red()),
            None => (clock(race.lap.now), ink(1.)),
        };
        let big = (h * 0.24).clamp(56., 100.);
        // As wide as most of them are, so that it does not grow and shrink all the time.
        let size = fits("−00.000", big, w, 1, p.u);
        p.fit([x, top, w, size * 1.2], &text, size, color);
        top += size * 1.2;
        let about = match (behind, race.other()) {
            (None, _) => t!("race-first").to_owned(),
            (Some(ms), None) if ms < 0. => t!("race-faster").to_owned(),
            (Some(_), None) => t!("race-slower").to_owned(),
            (Some(ms), Some(lap)) if ms < 0. => t!("race-faster-than", lap = lap),
            (Some(_), Some(lap)) => t!("race-slower-than", lap = lap),
        };
        let size = fits(&about, 29., w, 2, p.u);
        top += p.lines([x, top, w, 38.], &about, size, ink(1.), 2) + 6.;
        let mut rows = Vec::new();
        let time = |ms: u32| {
            if ms > 0 { clock(ms) } else { "–".into() }
        };
        if behind.is_some() {
            rows.push((t!("race-this"), time(race.lap.now)))
        }
        rows.push((t!("race-best"), time(race.best.unwrap_or(0))));
        rows.push((t!("race-last"), time(race.lap.last)));
        if more {
            if race.others {
                rows.push((t!("race-place"), self.place()))
            }
            rows.push((t!("race-fuel"), self.fuel()))
        }
        let fit = ((y + h - top) / LINE).floor().max(0.) as usize;
        rows.truncate(fit);
        top = y + h - rows.len() as f32 * LINE;
        for (name, value) in rows {
            p.fit([x, top, w * 0.48, LINE], name, 28., dim());
            p.right([x + w * 0.5, top, w * 0.5, LINE], &value, 30., ink(1.));
            top += LINE
        }
    }

    fn place(&self) -> String {
        let lap = self.race.lap;
        t!("race-place-of", place = lap.place, cars = lap.cars)
    }

    fn fuel(&self) -> String {
        match self.race.fuel() {
            Some(laps) => t!("race-laps", laps = decimal(laps, 1)),
            None => "–".into(),
        }
    }
}
