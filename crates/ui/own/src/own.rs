//! Shows one value of an address as a number, a graph, a ring or a text.
mod graph;
mod samples;
mod settings;
#[cfg(test)]
mod tests;

pub use samples::*;
pub use settings::settings;

use super::*;
use margo_ui_kit::own::{Fault, Look, Point, Setup, State, number, plain, text as said};
pub use margo_ui_kit::own::{Kept, read};
use pen::{Pen, fits};
use sheet::dim;

const TITLE: f32 = 42.;
const LINE: f32 = 36.;
/// From this shape on, the graph has its place beside the value.
const WIDE: f32 = 2.6;

/// Look once a second, on the controller. `visible` says whether its window can be seen.
pub fn watch(s: &mut Deck, visible: bool) {
    if s.access.viewer || !(visible || s.active && !s.strip.still()) {
        return;
    }
    let Some(page) = s.layouts.get(s.page) else {
        return;
    };
    let own = layout::seen(page).filter(|r| r.kind == kinds::OWN);
    let wanted: Vec<_> = own.map(|r| (r.id, read(s, r.id))).collect();
    margo_ui_kit::own::watch(&s.own, &wanted, now)
}

fn now() -> i64 {
    themes::clock().timestamp()
}

fn clock(at: i64) -> String {
    let at = chrono::DateTime::from_timestamp(at, 0).unwrap_or_default();
    let at = at.with_timezone(&chrono::Local);
    at.format("%H:%M").to_string()
}

/// What is wrong, and what helps.
pub fn why(fault: Fault) -> [&'static str; 2] {
    match fault {
        Fault::Reach => [t!("own-fault-reach"), t!("own-fault-reach-help")],
        Fault::Address => [t!("own-fault-address"), t!("own-fault-address-help")],
        Fault::Plain => [t!("own-fault-plain"), t!("own-fault-plain-help")],
        Fault::Refused => [t!("own-fault-refused"), t!("own-fault-refused-help")],
        Fault::Missing => [t!("own-fault-missing"), t!("own-fault-missing-help")],
        Fault::Often => [t!("own-fault-often"), t!("own-fault-often-help")],
        Fault::Broken => [t!("own-fault-broken"), t!("own-fault-broken-help")],
        Fault::Moved => [t!("own-fault-moved"), t!("own-fault-moved-help")],
        Fault::Page => [t!("own-fault-page"), t!("own-fault-page-help")],
        Fault::Large => [t!("own-fault-large"), t!("own-fault-large-help")],
        Fault::Key => [t!("own-fault-key"), t!("own-fault-key-help")],
        Fault::Store => [t!("own-fault-store"), t!("own-fault-store-help")],
    }
}

/// The value as the widget shows it.
struct Shown<'a> {
    text: String,
    number: Option<f64>,
    points: &'a [Point],
    /// Whether somebody just asked for a newer one.
    asks: bool,
    /// Why there is no newer one.
    old: Option<String>,
}

/// The widget while it is drawn.
struct View<'a> {
    s: &'a Deck,
    kept: &'a Kept,
    now: i64,
    /// Whether somebody touched it to see the graph.
    turned: bool,
}

pub fn draw(s: &Deck, item: layout::Widget, w: f32, h: f32, preview: bool) -> El {
    let state = s.own.lock().unwrap();
    let mut kept = read(s, item.id);
    let sample;
    // In the library it shows what it is for.
    let state = if preview && item.id == 0 {
        (sample, kept) = library(now());
        &sample
    } else {
        &*state
    };
    let v = View {
        s,
        kept: &kept,
        now: now(),
        turned: state.turned(item.id),
    };
    let still = preview || s.access.viewer;
    let mut p = Pen::new(item, w, h, [300., 200.], 1.25);
    v.all(&mut p, state, item.id, still);
    if still || kept.address.is_empty() {
        return p.done();
    }
    let address = kept.address.clone();
    let face = p.done().label(v.name());
    let again = move |s: &mut Deck| s.own.lock().unwrap().touch(item.id, &address, now());
    gesture(face, 1., again).key(format!("own-{}", item.id))
}

impl View<'_> {
    fn name(&self) -> String {
        match self.kept.name.as_str() {
            "" => t!("widgets-own").into(),
            name => name.into(),
        }
    }

    fn all(&self, p: &mut Pen, state: &State, id: u64, still: bool) {
        let kept = self.kept;
        if !kept.offered.is_empty() {
            return self.note(p, [t!("own-offered"), t!("own-offered-help")]);
        }
        if kept.address.is_empty() {
            return self.note(p, [t!("own-empty"), t!("own-empty-help")]);
        }
        if state.waits(&kept.address) {
            let (w, h) = (p.w, p.h);
            return p.waiting(!still, |p| {
                p.bar([4., 0., w * 0.5, TITLE], 30.);
                p.bar([4., TITLE + 8., w * 0.7, h - TITLE - 12.], h * 0.6)
            });
        }
        let fault = state.fault(&kept.address);
        let asks = state.asks(&kept.address);
        let Some(value) = state.value(kept) else {
            let choose = [t!("own-choose"), t!("own-choose-help")];
            let gone = [t!("own-gone"), t!("own-gone-help")];
            return match fault {
                Some(fault) if state.answer(&kept.address).is_none() => {
                    let [title, help] = why(fault);
                    self.note(p, [if asks { t!("own-asking") } else { title }, help])
                }
                _ if kept.value.is_none() => self.note(p, choose),
                _ => self.note(p, gone),
            };
        };
        let got = state.got(&kept.address).unwrap_or_default();
        let shown = Shown {
            text: match kept.look {
                Look::Text => plain(value),
                _ => said(value),
            },
            asks,
            number: number(value),
            points: state.points(id),
            old: fault.map(|fault| t!("own-old", time = clock(got), why = why(fault)[0])),
        };
        self.value(p, &shown)
    }

    /// A title and a sentence instead of a value.
    fn note(&self, p: &mut Pen, [title, help]: [&str; 2]) {
        let (w, h) = (p.w - 8., p.h);
        let name = if self.kept.name.is_empty() { 0. } else { TITLE };
        if name > 0. {
            p.fit([4., 0., w, TITLE], &self.kept.name, 30., dim())
        }
        let size = fits(title, 44., w, 2, p.u);
        let high = p.lines([4., name, w, size * 1.2], title, size, ink(1.), 2);
        let top = name + high + 6.;
        let lines = ((h - top) / LINE).floor() as usize;
        if lines > 0 {
            let size = fits(help, 29., w, lines, p.u);
            p.lines([4., top, w, LINE], help, size, dim(), lines);
        }
    }

    fn value(&self, p: &mut Pen, v: &Shown) {
        let (w, mut h) = (p.w - 8., p.h);
        let name = self.name();
        // It takes the place of the name, so that nothing else moves.
        let name = if v.asks { t!("own-asking") } else { &name };
        p.fit([4., 0., w, TITLE], name, 30., dim());
        if let Some(old) = &v.old {
            h -= LINE;
            p.fit([4., h, w, LINE], old, 25., sheet::orange())
        }
        let area = [4., TITLE + 4., w, h - TITLE - 8.];
        let look = match self.kept.look {
            Look::Number | Look::Ring if self.turned => Look::Graph,
            look => look,
        };
        match look {
            Look::Text => self.words(p, area, v),
            Look::Graph if v.number.is_some() => self.beside(p, area, v),
            Look::Ring if v.number.is_some() => self.ring(p, area, v),
            _ => self.number(p, area, v),
        }
    }

    /// As large as it fits, with the unit behind it.
    fn number(&self, p: &mut Pen, [x, y, w, h]: [f32; 4], v: &Shown) {
        let unit = &self.kept.unit;
        let most = (h * 0.8).min(230.);
        // Both get smaller together.
        let wide = |size: f32| {
            let behind = match unit.as_str() {
                "" => 0.,
                unit => pen::width(unit, size * 0.42) + size * 0.14,
            };
            pen::width(&v.text, size) + behind
        };
        let size = most * (w / wide(most)).min(1.);
        if size < 30. {
            return self.words(p, [x, y, w, h], v);
        }
        let high = size * 1.2;
        let top = y + (h - high) / 2.;
        let left = pen::width(&v.text, size) + 4.;
        p.fit([x, top, left.min(w), high], &v.text, size, tint(self.s));
        if !unit.is_empty() {
            let (behind, x) = (size * 0.42, x + left + size * 0.1);
            // Both stand on the same line.
            let area = [x, top + size * 0.39, (p.w - x).max(1.), behind * 1.2];
            p.fit(area, unit, behind, dim())
        }
    }

    fn words(&self, p: &mut Pen, [x, y, w, h]: [f32; 4], v: &Shown) {
        let text = match self.kept.unit.as_str() {
            "" => v.text.clone(),
            unit => format!("{} {unit}", v.text),
        };
        // The largest size at which all of it fits.
        let sizes = [84., 72., 62., 54., 46., 40., 34., 29., 25., 22.];
        let lines = |size: f32| ((h / (size * 1.18)).floor() as usize).max(1);
        let fine = |size: &f32| fits(&text, *size, w, lines(*size), p.u) >= *size;
        let size = sizes.into_iter().find(fine).unwrap_or(22.);
        let size = fits(&text, size, w, lines(size), p.u);
        p.lines([x, y, w, size * 1.18], &text, size, ink(1.), lines(size));
    }

    /// How far the value is on the way between both ends.
    fn ring(&self, p: &mut Pen, [x, y, w, h]: [f32; 4], v: &Shown) {
        let d = h.min(w);
        if d < 110. {
            return self.number(p, [x, y, w, h], v);
        }
        let part = v.number.map_or(0., |n| self.kept.part(n));
        let left = x + (w - d) / 2.;
        let bold = d * 0.085;
        let mut sketch = shapes::Sketch::new(p.u);
        // Open at the bottom, like a gauge.
        let arc = |part: f32| -> Vec<[f32; 2]> {
            let points = (0..=96).map(|i| {
                let turn = -0.375 + 0.75 * part * i as f32 / 96.;
                let (sin, cos) = (turn * std::f32::consts::TAU).sin_cos();
                let r = (d - bold) / 2.;
                [d / 2. + r * sin, d / 2. - r * cos]
            });
            points.collect()
        };
        sketch.line(&arc(1.), bold, ink(0.29));
        if part > 0. {
            sketch.line(&arc(part), bold, tint(self.s))
        }
        let area = p.area(left, y, d, d).label(t!("own-ring"));
        p.add(area.child(sketch.finish(d, d)));
        let inside = d * 0.66;
        let size = d * 0.27;
        p.middle(
            [left + (d - inside) / 2., y + d * 0.33, inside, size * 1.2],
            &v.text,
            size,
            ink(1.),
        );
        if !self.kept.unit.is_empty() {
            let size = (d * 0.12).max(22.);
            let wide = d * 0.44;
            let area = [left + (d - wide) / 2., y + d * 0.68, wide, size * 1.3];
            p.middle(area, &self.kept.unit, size, dim())
        }
    }

    /// The graph, and the newest value on top of it or to its left.
    fn beside(&self, p: &mut Pen, [x, y, w, h]: [f32; 4], v: &Shown) {
        if w > h * WIDE {
            let left = (w * 0.28).clamp(190., 420.);
            self.number(p, [x, y, left, h], v);
            return self.graph(p, [x + left + 24., y, w - left - 24., h], v.points);
        }
        if h < 210. {
            // There is room for one of them, and a touch goes from one to the other.
            return if self.turned {
                self.graph(p, [x, y, w, h], v.points)
            } else {
                self.number(p, [x, y, w, h], v)
            };
        }
        let top = (h * 0.34).clamp(80., 170.);
        self.number(p, [x, y, w, top], v);
        self.graph(p, [x, y + top + 10., w, h - top - 10.], v.points)
    }
}
