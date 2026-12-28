//! What coding agents do: a list of them, what one asks or did, and how much of the plan is left.
mod ask;
mod card;
mod samples;
mod settings;
#[cfg(test)]
mod tests;

pub use card::need;
pub use margo_ui_kit::agents::*;
pub use samples::*;
pub use settings::settings;

use super::*;
use pen::Pen;
use sheet::{Button, Front, Line, Sheet, ago, dim, green, lasts, red};
use std::cell::Cell;

/// What the widget is made for, in pixels of the display. Smaller ones shrink a little.
const BASE: [f32; 2] = [370., 300.];
/// The size that the library shows.
const USUAL: [f32; 2] = [560., 450.];
/// From this width on an agent stands beside the list.
const BESIDE: f32 = 960.;
/// From this width on the limits have a place of their own.
const ROOMY: f32 = 1500.;
/// How high the limits are below a list, and the least height that has room for both.
const BARS: f32 = 104.;
const TALL: f32 = 420.;
const GAP: f32 = 36.;
const HEAD: f32 = 64.;

/// One widget while it is drawn.
struct View<'a> {
    a: &'a Agents,
    sheet: Sheet,
    /// The question that it shows with buttons, and whether all of it is there.
    asked: Cell<Option<(u64, bool)>>,
}

/// Whether an agent waits for an answer that can be given here.
pub fn waits(s: &Deck) -> bool {
    !s.agents.lock().unwrap().asks.is_empty()
}

/// Whether the open screen shows one of them.
fn here(s: &Deck) -> bool {
    let page = s.layouts.get(s.page);
    page.is_some_and(|page| layout::seen(page).any(|r| r.kind == kinds::AGENTS))
}

/// Runs once a second on the controller.
pub fn watch(s: &Deck) {
    let on = |page: &Vec<layout::Widget>| page.iter().any(|r| r.kind == kinds::AGENTS);
    let shown = s.active && !s.access.viewer;
    let here = here(s);
    let wanted = shown && s.layouts.iter().any(on);
    follow(&s.agents, wanted, shown && here, s.strip.agents)
}

/// Opens the settings of this widget in the main window, from the touch display too.
fn set_up(s: &mut Deck, id: u64) {
    let go = move |s: &mut Deck| {
        let find = |page: &Vec<layout::Widget>| page.iter().position(|r| r.id == id);
        let mut all = s.layouts.iter().enumerate();
        if let Some((page, i)) = all.find_map(|(p, page)| Some((p, find(page)?))) {
            select_page(s, page);
            s.panel = page + 2;
            layout::select(s, i)
        }
    };
    match &s.controller {
        Some(c) => {
            c.update(move |d, _| go(d));
            c.open()
        }
        None => go(s),
    }
}

pub fn draw(s: &Deck, item: layout::Widget, w: f32, h: f32, preview: bool) -> El {
    let agents = s.agents.lock().unwrap();
    let name = t!("widgets-agents");
    let id = item.id;
    let sample;
    let a = if preview && agents.sessions.is_empty() {
        sample = Agents::sample();
        &sample
    } else {
        &*agents
    };
    if !a.used() {
        let button = Some((format!("agents-set-up-{id}"), t!("common-set-up")));
        let press = move |s: &mut Deck| set_up(s, id);
        return connections::page(s, "ask", name, t!("agents-help"), button, press, w, h);
    }
    if let Some(why) = a.shut {
        let text = match why {
            Shut::Taken => t!("agents-port"),
            Shut::Failed => t!("agents-no-door"),
        };
        return connections::page(s, "ask", name, text, None, |_: &mut Deck| {}, w, h);
    }
    let base = if item.w == 0 { USUAL } else { BASE };
    let mut p = Pen::new(item, w, h, base, 1.);
    let sheet = Sheet::new(s, id, preview);
    let asked = Cell::new(None);
    let view = View { a, sheet, asked };
    view.all(&mut p);
    let asked = view.asked.get();
    drop(agents);
    if !preview {
        s.agents.lock().unwrap().show(id, asked)
    }
    p.done()
}

fn blue_tile() -> Color {
    Color::srgb(sheet::BLUE)
}

/// What an agent does right now, in a few words.
fn state(a: &Agents, s: &Session) -> String {
    if a.ask(&s.id).is_some() {
        return t!("agents-question").into();
    }
    match s.state {
        State::Ready => t!("common-ready").into(),
        State::Working => t!("agents-working", time = lasts(s.since)),
        State::Waiting => t!("agents-terminal").into(),
        State::Done => t!("agents-done", ago = ago(s.since)),
        State::Failed => t!("agents-failed", ago = ago(s.since)),
    }
}

impl View<'_> {
    /// Opens an agent, or the list without one.
    fn go(&self, to: Option<&str>) -> impl Fn(&mut Deck) + use<> {
        let (id, to) = (self.sheet.id, to.unwrap_or_default().to_owned());
        move |s| {
            s.agents.lock().unwrap().open.insert(id, to.clone());
        }
    }

    fn all(&self, p: &mut Pen) {
        let open = self.a.open.get(&self.sheet.id);
        let chosen = open.and_then(|id| self.a.session(id));
        // Who asks comes up by itself, unless somebody wants to see the list.
        let asks = self.a.asks.iter().find_map(|q| self.a.session(&q.session));
        let first = asks.filter(|_| open.is_none_or(|id| !id.is_empty()));
        if p.w < BESIDE {
            return match chosen.or(first) {
                Some(s) => self.one(p, s, true),
                None => self.list(p, None, true),
            };
        }
        let shown = chosen.or(asks).or_else(|| self.a.sorted().first().copied());
        let limits = p.w >= ROOMY && self.a.limits.iter().any(Option::is_some);
        let third = if limits { 430. + GAP } else { 0. };
        let left = ((p.w - third) * 0.4).clamp(420., 760.);
        let part = |p: &Pen, w: f32| Pen::part(p, w, p.h);
        let mut list = part(p, left);
        self.list(&mut list, shown, !limits);
        p.add(list.done().absolute(0., 0.));
        if let Some(s) = shown {
            let mut one = part(p, p.w - third - left - GAP);
            self.one(&mut one, s, false);
            p.add(one.done().absolute((left + GAP) * p.u, 0.))
        }
        if limits {
            let mut bars = part(p, third - GAP);
            bars.fit(
                [4., 0., bars.w - 8., 52.],
                t!("agents-limits"),
                36.,
                ink(1.),
            );
            let high = ((p.h - HEAD) / 2.).min(150.);
            for (i, limit) in self.a.limits.iter().enumerate() {
                let y = HEAD + 16. + i as f32 * high;
                bar(&mut bars, [4., y, third - GAP - 8.], i, limit.as_ref())
            }
            p.add(bars.done().absolute((p.w - third + GAP) * p.u, 0.))
        }
    }

    /// All agents, and below them the limits where these have no other place.
    fn list(&self, p: &mut Pen, shown: Option<&Session>, limits: bool) {
        let count = self.a.asks.len();
        let (end, color) = match count {
            0 => (t!("agents-calm").to_owned(), dim()),
            _ => (t!("agents-asks-count", count = count), pen::amber()),
        };
        let some = !self.a.sessions.is_empty();
        let end = if some { end.as_str() } else { "" };
        self.sheet.head(p, t!("widgets-agents"), end, color, "");
        let limits = limits && p.h >= TALL && self.a.limits.iter().any(Option::is_some);
        let room = p.h - if limits { BARS + 14. } else { 0. };
        if limits {
            let w = (p.w - 8. - GAP) / 2.;
            for (i, limit) in self.a.limits.iter().enumerate() {
                let x = 4. + i as f32 * (w + GAP);
                bar(p, [x, room + 14., w], i, limit.as_ref())
            }
        }
        let mut list = Pen::part(p, p.w, room);
        if some {
            let sorted = self.a.sorted();
            let lines: Vec<_> = sorted
                .iter()
                .map(|s| self.line(s, shown, p.w - 175.))
                .collect();
            self.sheet
                .lines(&mut list, HEAD, "agents", &lines, |id: &String| {
                    self.go(Some(id))
                })
        } else {
            let y = HEAD + ((room - HEAD) / 2. - 60.).max(0.);
            list.middle([8., y, p.w - 16., 50.], t!("agents-none"), 34., ink(1.));
            let area = [8., y + 54., p.w - 16., 64.];
            list.middle(area, t!("agents-none-help"), 28., dim())
        }
        p.add(list.done().absolute(0., 0.))
    }

    fn line(&self, s: &Session, shown: Option<&Session>, room: f32) -> Line<String> {
        let asks = self.a.ask(&s.id).is_some();
        let (glyph, fill) = match s.state {
            _ if asks => ("ask", Color::srgb(sheet::BROWN)),
            State::Waiting => ("keyboard", Color::srgb(sheet::BROWN)),
            State::Working => ("setup", blue_tile()),
            State::Done => ("check", Color::srgb(sheet::TEAL)),
            State::Failed => ("caution", Color::srgb(sheet::RED)),
            State::Ready => ("time", blue_tile()),
        };
        let here = shown.is_some_and(|other| other.id == s.id);
        // What it does matters more than what it is called.
        let short = state(self.a, s);
        let about = format!("{short} · {}", s.tool.name());
        let about = if pen::width(&about, 27.) > room {
            short
        } else {
            about
        };
        Line {
            front: Front::Tile(glyph, fill),
            name: s.name.clone(),
            about,
            end: String::new(),
            alarm: here.then(|| if asks { pen::amber() } else { blue() }),
            to: Some(s.id.clone()),
            key: format!("agent-{}", s.id),
        }
    }

    /// One agent: what it asks, or what it did. Alone it also leads back to the list.
    fn one(&self, p: &mut Pen, s: &Session, alone: bool) {
        let ask = self.a.ask(&s.id);
        let name = match ask {
            Some(_) => t!("agents-asks", name = s.name),
            None => s.name.clone(),
        };
        let about = match ask {
            Some(ask) => ask::question(ask.act).to_owned(),
            None => state(self.a, s),
        };
        let top = if alone {
            self.sheet.page(p, &name, &about, "", self.go(None));
            100.
        } else {
            p.fit([4., 0., p.w - 8., 48.], &name, 36., ink(1.));
            p.fit([4., 48., p.w - 8., 36.], &about, 27., dim());
            96.
        };
        match ask {
            Some(ask) => self.ask(p, top, ask),
            None => steps(p, top, s),
        }
    }
}

/// The last things that it did, as many as fit.
fn steps(p: &mut Pen, top: f32, s: &Session) {
    const HIGH: f32 = 62.;
    if s.steps.is_empty() {
        let area = [4., top, p.w - 8., 80.];
        return p.fit(area, t!("agents-no-steps"), 28., dim());
    }
    let fits = ((p.h - top) / HIGH).floor().max(1.) as usize;
    let from = s.steps.len().saturating_sub(fits);
    for (i, step) in s.steps[from..].iter().enumerate() {
        let y = top + i as f32 * HIGH;
        if i > 0 {
            p.fill([4., y - 1., p.w - 8., 2.], 0., ink(1.).alpha(0.12))
        }
        let (glyph, color, end) = match step.end {
            None => ("time", blue(), t!("common-now").to_owned()),
            Some((_, false)) => ("close", red(), String::new()),
            Some((end, true)) => ("check", green(), took(end - step.at)),
        };
        p.symbol([8., y + 15.], 32., glyph, pen::solid(color));
        let w = if end.is_empty() {
            0.
        } else {
            pen::width(&end, 27.) + 8.
        };
        p.right([p.w - w - 4., y, w, HIGH], &end, 27., dim());
        let area = [58., y, p.w - w - 78., HIGH];
        p.fit(area, &words(step), 30., ink(1.))
    }
}

/// How much is left, and when it is full again.
fn bar(p: &mut Pen, [x, y, w]: [f32; 3], i: usize, limit: Option<&Limit>) {
    let name = [t!("agents-hours"), t!("agents-week")][i];
    let Some(limit) = limit else {
        return;
    };
    let left = left(limit, chrono::Local::now().timestamp());
    let end = format!("{left:.0} %");
    let room = pen::width(&end, 32.) + 6.;
    let low = left < 15.;
    let color = if low { red() } else { ink(1.) };
    p.right([x + w - room, y, room, 40.], &end, 32., color);
    p.fit([x, y, w - room - 10., 40.], name, 28., dim());
    p.fill([x, y + 46., w, 12.], 6., ink(1.).alpha(0.16));
    let fill = if low { red() } else { blue() };
    p.fill([x, y + 46., (w * left / 100.).max(12.), 12.], 6., fill);
    if left < 100. {
        let when = t!("agents-again", when = again(limit.again));
        p.fit([x, y + 62., w, 40.], &when, 25., dim())
    }
}

/// How much is left, in percent. All of it once the limit started again, although no agent told
/// so yet.
fn left(limit: &Limit, now: i64) -> f32 {
    if limit.again <= now {
        return 100.;
    }
    (100. - limit.used).clamp(0., 100.)
}

/// How long a step took.
fn took(seconds: i64) -> String {
    match seconds {
        s @ ..60 => t!("common-seconds-short", count = s.max(1)),
        s => t!("common-minutes-short", count = s / 60),
    }
}

fn words(step: &Step) -> String {
    let what = &step.what;
    match step.act {
        Act::Read => t!("agents-read", what = what),
        Act::Write => t!("agents-write", what = what),
        Act::Search => t!("agents-search", what = what),
        Act::Web => t!("agents-web", what = what),
        Act::Run | Act::Other => what.clone(),
    }
}

/// The time when a limit starts again, with its day when that is not today.
fn again(at: i64) -> String {
    use chrono::{Local, TimeZone};
    use language::dates::Written;

    let Some(at) = Local.timestamp_opt(at, 0).single() else {
        return String::new();
    };
    let today = at.date_naive() == Local::now().date_naive();
    at.written(if today { "%H:%M" } else { "%a %H:%M" })
}
