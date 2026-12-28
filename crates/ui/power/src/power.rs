//! The price of power now, the hours ahead, and when to start something that needs a lot of it.
mod bars;
mod card;
mod samples;
mod settings;
mod start;
#[cfg(test)]
mod tests;

pub use card::{need, waits, watch};
pub use samples::*;
pub use settings::settings;

use super::*;
use margo_ui_kit::power::{
    self as service, Adds, Advice, JOBS, Prices, Slot, State, Why, clock, day, local, lowest, story,
};
use pen::{Pen, fits};
use remind::BUTTON;
use sheet::dim;

/// Where the start gets room beside the words, and where the bars do.
const TWO: f32 = 560.;
const THREE: f32 = 1000.;
/// From this height on there is a second row where not all fits beside each other.
const HIGH: f32 = 440.;
/// Below this height the words have no title.
const LOW: f32 = 250.;
/// From this height on they have the lowest price too.
const LOWEST: f32 = 330.;
const GAP: f32 = 36.;
const TITLE: f32 = 42.;
const LINE: f32 = 38.;

fn now() -> i64 {
    themes::clock().timestamp()
}

/// The names of the things to start, in the texts and as icons.
const NAMES: [&str; JOBS] = ["dish", "wash", "car"];

fn adds(adds: Adds) -> &'static str {
    match adds {
        Adds::Nothing => "nothing",
        Adds::Tax => "tax",
        Adds::Transport => "transport",
        Adds::Both => "both",
        Adds::Own => "own",
    }
}

/// A text that takes a second line, and gets smaller, before anything of it is lost.
struct Lines<'a> {
    text: &'a str,
    size: f32,
    high: f32,
}

impl<'a> Lines<'a> {
    fn new(p: &Pen, text: &'a str, size: f32, w: f32) -> Self {
        let size = fits(text, size, w, 2, p.u);
        let high = if pen::width(text, size * p.u) <= w * p.u {
            size * 1.25
        } else {
            let small = size * 0.86;
            let lines = pen::wrap(text, small * p.u, w * p.u, 2).len();
            lines as f32 * small * 1.18 + 4.
        };
        Self { text, size, high }
    }

    fn draw(&self, p: &mut Pen, [x, y, w]: [f32; 3], c: Color) {
        p.lines([x, y, w, self.size * 1.25], self.text, self.size, c, 2);
    }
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
    let state = s.power.lock().unwrap();
    let sample;
    // In the library it shows what it is for, even before there are prices.
    let state = if preview && item.id == 0 && state.prices(now).is_none() {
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
    let silent = state.prices(now).is_none() && state.why() == Why::Silent;
    if v.still || !silent {
        return p.done();
    }
    let again = |s: &mut Deck| s.power.lock().unwrap().again(crate::power::now());
    let face = p.done().label(t!("widgets-power"));
    gesture(face, 1., again).key(format!("power-again-{}", item.id))
}

impl View<'_> {
    fn all(&self, p: &mut Pen) {
        let Some(prices) = self.state.prices(self.now) else {
            return self.nothing(p);
        };
        let advice = self.state.advice(&prices, self.now);
        let (prices, advice) = (&prices, advice.as_ref());
        let (w, h) = (p.w, p.h);
        let left = w * 0.46;
        let start = w - left - GAP - 4.;
        if w < TWO || start::button(start) * p.u < sheet::TOUCH {
            if h < HIGH {
                return self.words(p, [4., 0., w - 8., h], prices, true);
            }
            let top = (h * 0.5).max(LOW);
            self.words(p, [4., 0., w - 8., top], prices, true);
            return self.start(p, [4., top + 24., w - 8., h - top - 24.], prices, advice);
        }
        if w < THREE {
            let bars = h >= HIGH;
            let top = if bars { (h * 0.5).max(LOW) } else { h };
            self.words(p, [4., 0., left - 4., top], prices, !bars);
            self.start(p, [left + GAP, 0., start, top], prices, advice);
            if bars {
                self.bars(p, [4., top + 24., w - 8., h - top - 24.], prices, advice)
            }
            return;
        }
        let left = (w * 0.27).min(480.);
        let right = (w * 0.25).clamp(300., 440.);
        let x = left + GAP;
        self.words(p, [4., 0., left - 4., h], prices, false);
        self.bars(p, [x, 0., w - right - GAP - x, h], prices, advice);
        self.start(p, [w - right, 0., right - 4., h], prices, advice)
    }

    /// Why there is no price, or the shapes of one that is on its way.
    fn nothing(&self, p: &mut Pen) {
        let (w, h) = (p.w, p.h);
        let city = self.state.city().unwrap_or_default();
        let (text, short) = match self.state.why() {
            Why::Waits => {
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
            Why::NoPlace => (t!("power-no-place").to_owned(), None),
            Why::Silent => (t!("power-silent").to_owned(), None),
            Why::Untyped => (t!("power-untyped").to_owned(), None),
            Why::Outside => (
                t!("power-outside", city = city),
                Some(t!("power-outside-short", city = city)),
            ),
        };
        p.symbol([4., 4.], 48., "bolt", ink(1.));
        p.fit([68., 0., w - 72., 56.], t!("widgets-power"), 34., ink(1.));
        let lines = ((h - 72.) / 32.).floor().max(1.) as usize;
        let area = [4., 72., w.min(1000.) - 8., 34.];
        // The long text says more, where there is room for it.
        let size = 28.;
        let room = |text: &str| pen::wrap(text, size * 0.86 * p.u, area[2] * p.u, 99).len();
        let text = short.filter(|_| room(&text) > lines).unwrap_or(text);
        let size = fits(&text, size, area[2], lines, p.u);
        p.lines(area, &text, size, dim(), lines);
    }

    /// The price now, what it does next, and the lowest one. `note` says what is in the price,
    /// where no bars do.
    fn words(&self, p: &mut Pen, [x, y, w, h]: [f32; 4], prices: &Prices, note: bool) {
        let zone = self.state.zone();
        let here = |s: &&Slot| s.at <= self.now && s.until > self.now;
        let Some(slot) = prices.slots.iter().find(here) else {
            return;
        };
        let title = if h < LOW { 0. } else { TITLE };
        if title > 0. {
            p.fit([x, y, w, TITLE], t!("power-now"), 34., ink(1.))
        }
        let mut end = y + h;
        if note {
            let text = t!("power-adds", adds = adds(prices.adds));
            let text = Lines::new(p, &text, 25., w);
            end -= text.high;
            text.draw(p, [x, end, w], dim())
        }
        let cheap = lowest(&prices.slots, self.now).filter(|_| h >= LOWEST);
        if let Some(cheap) = cheap {
            let price = prices.money.price_unit(cheap.price);
            let day = day(cheap.at, self.now, zone).name();
            // The one that counts now has no other time than now.
            let time = clock(cheap.at.max(self.now), zone);
            let text = t!("power-lowest-at", price = price, day = day, time = time);
            let text = Lines::new(p, &text, 32., w);
            // Some space to what follows.
            let below = if note { 12. } else { 0. };
            end -= text.high + 34. + below;
            p.fit([x, end, w, 32.], t!("power-lowest"), 26., dim());
            text.draw(p, [x, end + 34., w], ink(1.))
        }
        let top = y + title;
        let number = prices.money.price(slot.price);
        let per = t!("power-per-kwh");
        let unit = prices.money.unit();
        let most = ((end - top - LINE * 2.) / 1.05).clamp(56., 170.);
        let small = |size: f32| (size * 0.25).clamp(24., 34.);
        let wide = |size: f32| {
            let beside = pen::width(per, small(size)).max(pen::width(unit, small(size)));
            pen::width(&number, size) + size * 0.12 + beside + 10.
        };
        // The small words do not shrink as fast as the digits.
        let sizes = (0..12).map(|i| most * 0.94_f32.powi(i));
        let size = sizes.into_iter().find(|size| wide(*size) <= w);
        let size = size.unwrap_or(most * 0.5);
        let number_w = pen::width(&number, size) + 4.;
        let area = [x - size * 0.05, top, number_w + 8., size * 1.05];
        p.text(area, &number, size, ink(1.));
        let after = x + number_w + size * 0.12;
        let line = small(size) * 1.2;
        let middle = top + size * 0.55;
        for (i, text) in [unit, per].into_iter().enumerate() {
            let area = [after, middle - line * (1 - i) as f32, w - (after - x), line];
            p.fit(area, text, small(size), ink(1.))
        }
        let top = top + size * 1.05 + 2.;
        let says = story(&prices.slots, self.now).map(|s| s.line(self.now, zone));
        let says = says.unwrap_or_default();
        let lines = (((end - top) / 31.).floor().max(1.) as usize).min(4);
        let size = fits(&says, 30., w, lines, p.u);
        p.lines([x, top, w, LINE], &says, size, dim(), lines);
    }
}
