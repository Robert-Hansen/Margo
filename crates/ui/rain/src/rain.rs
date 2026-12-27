//! Rain in the next two hours: the next change in large words, a graph and the hours after.
mod card;
mod graph;
mod hours;
mod samples;
#[cfg(test)]
mod tests;
mod watch;

pub use card::{card, waits};
pub use samples::*;
pub use watch::watch;

use super::*;
use margo_ui_kit::rain::{AHEAD, DRY, Hour, Rain, Source, State, clock, snows};
use pen::Pen;

/// Where the graph gets room beside the words, and where the hours do.
const TWO: f32 = 600.;
const THREE: f32 = 1000.;
/// From this height on the graph goes below the words where there is no room beside them.
const HIGH: f32 = 440.;
/// Below this height the button is only a bell.
const LOW: f32 = 250.;
const GAP: f32 = 36.;
const BUTTON: f32 = 84.;
const TITLE: f32 = 42.;
const LINE: f32 = 38.;

/// For text that matters less.
fn dim() -> Color {
    ink(0.78)
}

fn now() -> i64 {
    themes::clock().timestamp()
}

/// The widget while it is drawn.
struct View<'a> {
    s: &'a Deck,
    state: &'a State,
    id: u64,
    now: i64,
    /// A picture of the widget, which nobody can touch.
    still: bool,
}

pub fn draw(s: &Deck, item: layout::Widget, w: f32, h: f32, preview: bool) -> El {
    let now = now();
    let state = s.rain.lock().unwrap();
    let sample;
    // In the library it shows what it is for, even before there is a forecast.
    let state = if preview && item.id == 0 && state.rain(now).is_none() {
        sample = State::sample(now);
        &sample
    } else {
        &*state
    };
    let v = View {
        s,
        state,
        id: item.id,
        now,
        still: preview || s.access.viewer,
    };
    let mut p = Pen::new(item, w, h, [300., 200.], 1.25);
    v.all(&mut p);
    p.done()
}

/// The size at which a text fits in so many lines. Some fonts are much wider than others.
fn fits(text: &str, size: f32, w: f32, lines: usize, u: f32) -> f32 {
    let whole = |size: f32| {
        // `Pen::lines` makes text that takes more than one line this much smaller.
        let small = size * 0.86 * u;
        let all = pen::wrap(text, small, w * u, lines);
        all.iter().all(|line| pen::width(line, small) <= w * u)
    };
    let sizes = [1., 0.92, 0.84, 0.76, 0.7].map(|part| size * part);
    sizes.into_iter().find(|s| whole(*s)).unwrap_or(sizes[4])
}

/// Whose forecast the graph shows, for the settings of the widget.
pub fn source(s: &Deck) -> El {
    let state = s.rain.lock().unwrap();
    let name = state.rain(now()).map(|rain| match rain.source {
        Source::Met => "MET Norway",
        Source::OpenMeteo => "Open-Meteo",
    });
    let help = t!("weather-rain-source-help");
    controls::setting(
        t!("weather-rain-source"),
        help,
        controls::body(name.unwrap_or("–")),
    )
}

impl View<'_> {
    fn all(&self, p: &mut Pen) {
        let Some(rain) = self.state.rain(self.now) else {
            return self.nothing(p);
        };
        let (w, h) = (p.w, p.h);
        let place = self.state.city().unwrap_or_default();
        if w < TWO {
            if h < HIGH {
                return self.words(p, [4., 0., w - 8., h]);
            }
            let top = (h * 0.54).max(LOW);
            self.words(p, [4., 0., w - 8., top]);
            return self.graph(p, [4., top + 24., w - 8., h - top - 24.], rain, place);
        }
        let left = (w * if w < THREE { 0.46 } else { 0.32 }).min(620.);
        self.words(p, [4., 0., left - 4., h]);
        let x = left + GAP;
        let hours: Vec<&Hour> = self.state.hours(self.now).collect();
        let right = if w < THREE || hours.is_empty() {
            0.
        } else {
            (w * 0.24).clamp(290., 440.)
        };
        let end = if right > 0. { w - right - GAP } else { w - 4. };
        self.graph(p, [x, 0., end - x, h], rain, place);
        if right > 0. {
            self.hours(p, [w - right, 0., right - 4., h], &hours)
        }
    }

    /// Why there is no forecast, or the shapes of one that is on its way.
    fn nothing(&self, p: &mut Pen) {
        let known = self.state.city().is_some();
        if known && self.state.waits() {
            let (w, h) = (p.w, p.h);
            let words = w.min((w * 0.46).max(290.));
            return p.waiting(!self.still, |p| {
                p.bar([4., 0., words * 0.4, TITLE], 34.);
                p.bar([4., TITLE + 6., words * 0.75, 90.], 90.);
                p.bar([4., TITLE + 104., words * 0.9, LINE], 28.);
                if w >= TWO {
                    p.bone([words + GAP, 0., w - words - GAP, h], 28.)
                }
            });
        }
        let text = if known {
            t!("weather-rain-silent")
        } else {
            t!("weather-rain-no-place")
        };
        p.symbol([4., 4.], 48., "rain", ink(1.));
        p.fit([68., 0., p.w - 72., 56.], t!("widgets-rain"), 34., ink(1.));
        let lines = ((p.h - 72.) / 32.).floor().max(1.) as usize;
        p.lines([4., 72., p.w - 8., 34.], text, 28., dim(), lines.min(5));
    }

    /// How long it stays as it is, what comes then, and the button.
    fn words(&self, p: &mut Pen, [x, y, w, h]: [f32; 4]) {
        let Some(story) = self.state.story(self.now) else {
            return;
        };
        let (title, number, unit) = story.head();
        let low = h < LOW;
        let reminder = self.state.reminder();
        let asks = !story.wet && (reminder.is_some() || self.state.can_remind(self.now));
        let button = if asks && !low { BUTTON + 12. } else { 0. };
        // In a low widget the line has the room that is left, otherwise two lines.
        let line = if low { h - TITLE - 72. } else { LINE * 2. };
        let room = h - button - TITLE - line;
        let number = number.to_string();
        let wide =
            |size: f32| pen::width(&number, size) + size * 0.14 + pen::width(unit, size * 0.4) + 6.;
        let beside = if asks && low { BUTTON + 12. } else { 0. };
        let most = (room / 1.05).clamp(56., 210.);
        let size = most * ((w - beside) / wide(most)).min(1.);
        // What is left over goes around the words, up to a point.
        let spare = ((room - size * 1.05) / 2.).clamp(0., 40.);
        let mut top = y + spare;
        p.fit([x, top, w - beside, TITLE], &title, 34., ink(1.));
        top += TITLE;
        let number_w = pen::width(&number, size) + 4.;
        // Large digits have some space before them, which would look like a step.
        let digits = x - size * 0.05;
        p.text(
            [digits, top, number_w + 8., size * 1.05],
            &number,
            size,
            ink(1.),
        );
        let after = x + number_w + size * 0.12;
        let area = [after, top + size * 0.38, w - (after - x), size * 0.6];
        p.text(area, unit, size * 0.4, ink(1.));
        top += size * 1.05;
        let says = match reminder.filter(|_| low) {
            Some(_) => self.told(),
            None => story.line(),
        };
        let (text, high, lines) = if low {
            (27., 32., (line / 32.).floor().max(1.) as usize)
        } else {
            (30., LINE, 2)
        };
        let text = fits(&says, text, w, lines, p.u);
        p.lines([x, top + 2., w, high], &says, text, dim(), lines);
        if asks {
            let area = if low {
                [x + w - BUTTON, y, BUTTON, BUTTON]
            } else {
                [x, y + h - BUTTON, w.min(520.), BUTTON]
            };
            self.button(p, area, low)
        }
    }

    /// What the button does, or did.
    fn told(&self) -> String {
        match self.state.reminder().map(|r| r.at()) {
            None => t!("weather-rain-tell").into(),
            Some(None) => t!("weather-rain-tells").into(),
            Some(Some(at)) => t!("weather-rain-tells-at", time = clock(at)),
        }
    }

    /// Asks Margo to tell before it rains, or takes that back.
    fn button(&self, p: &mut Pen, area: [f32; 4], small: bool) {
        let on = self.state.reminder().is_some();
        let fill = if on { blue() } else { ink(0.32) };
        let color = if on { pen::over(fill) } else { ink(1.) };
        let glyph = if on { "check" } else { "bell" };
        let name = self.told();
        let [x, y, w, h] = area;
        let mut inside = Pen::part(p, w, h);
        let icon = 36.;
        let left = if small { (w - icon) / 2. } else { 22. };
        inside.symbol([left, (h - icon) / 2.], icon, glyph, color);
        if !small {
            inside.fit([74., 0., w - 92., h], &name, 28., color)
        }
        let face = p
            .area(x, y, w, h)
            .radius(24. * p.u)
            .fill(fill)
            .label(name)
            .child(inside.done());
        p.add(if self.still {
            face
        } else {
            let touch = |s: &mut Deck| s.rain.lock().unwrap().toggle(now());
            gesture(face, p.u, touch).key(format!("rain-tell-{}", self.id))
        })
    }
}
