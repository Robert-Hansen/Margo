//! How long each program was in front: a list with their times, and the day as blocks in their
//! colours. It is off until somebody turns it on, because it says what a person does.
mod chart;
mod samples;
mod settings;
#[cfg(test)]
mod tests;

pub use margo_ui_kit::day::*;
pub use samples::*;
pub use settings::settings;

use super::*;
use pen::Pen;
use sheet::{Button, Press, Sheet, dim};

/// What the widget is made for, in pixels of the display. Smaller ones shrink a little.
const BASE: [f32; 2] = [370., 300.];
/// The size that the library shows.
const USUAL: [f32; 2] = [1100., 420.];
/// From this width on the day stands beside the list.
const BESIDE: f32 = 900.;
/// The least height of a list, and of a day with its title below it.
const LIST: f32 = 300.;
const DAY: f32 = 280.;
const GAP: f32 = 40.;
/// The height of a title, and of one beside the arrows of the day.
const HEAD: f32 = 64.;
const LEVEL: f32 = 88.;
/// The colours of the programs, for a dark ground and for a light one.
const PAINTS: [[u32; 2]; COLORS] = [
    [0xFFE08A, 0x9A6B00],
    [0xFF9F5A, 0xC2480A],
    [0x8CC6FF, 0x1F62C8],
    [0x8FE3C0, 0x0F7A5C],
    [0xF08BB4, 0xB02A6B],
    [0xB79CFF, 0x6A41C4],
    [0xC6D94A, 0x5C7300],
    [0xE06C75, 0x8C1D2C],
];

/// One widget while it is drawn.
struct View<'a> {
    time: &'a Time,
    sheet: Sheet,
    open: Open,
}

fn enabled(s: &Deck, id: u64) -> bool {
    s.work.config(id).is_some_and(|v| v.1 == 1)
}

fn enable(s: &mut Deck, id: u64, on: bool) {
    s.work.set(id, String::new(), on as u8);
    s.work.save();
    access::audit(s, "time of programs", on);
    // It ends at once. It begins with the next second.
    if !wanted(s) {
        s.day.lock().unwrap().follow(false, || Duration::ZERO)
    }
}

/// Whether the widget is turned on anywhere, also on a screen that nobody sees now.
fn wanted(s: &Deck) -> bool {
    let mut all = s.layouts.iter().flatten();
    !s.access.viewer && all.any(|r| r.kind == kinds::DAY && enabled(s, r.id))
}

/// Runs once a second on the controller. `idle` says how long nobody touched anything. Somebody
/// who only watches never gets to the times of the owner, so the file is not even read.
pub fn watch(s: &Deck, idle: impl FnOnce() -> Duration) {
    if !shows::on() && !s.access.viewer {
        s.day.lock().unwrap().follow(wanted(s), idle)
    }
}

/// How long something took, without the seconds.
fn length(seconds: u32) -> String {
    match (seconds / 3600, seconds / 60 % 60) {
        (0, minutes) => t!("common-minutes-short", count = minutes),
        (hours, 0) => t!("common-hours-short", count = hours),
        (hours, minutes) => t!("common-hours-minutes", hours = hours, minutes = minutes),
    }
}

fn paint(program: &Program) -> Color {
    let ground = pen::solid(ink(0.17));
    let Some(paints) = program.color.and_then(|color| PAINTS.get(color)) else {
        return ink(0.55);
    };
    let color = themes::dye(paints[usize::from(pen::light())]);
    // Some themes have widgets in colours of their own.
    if themes::contrast(color, ground) < 1.8 {
        pen::mix(color, ink(1.), 0.5)
    } else {
        color
    }
}

/// What stands on the widget before it counts: what is kept, where, and for how long.
fn promise(time: &Time) -> String {
    let days = t!("dates-days", count = time.kept().keep);
    let text = t!("day-off-help", days = days);
    if margo_ui_kit::front::partly() {
        format!("{text}\n{}", t!("day-partly"))
    } else {
        text
    }
}

pub fn draw(s: &Deck, item: layout::Widget, w: f32, h: f32, preview: bool) -> El {
    let id = item.id;
    let sheet = Sheet::new(s, id, preview);
    let shared = s.day.lock().unwrap();
    let explain =
        |title, text: &str, button| sheet.explain(item, [w, h], "time", [title, text], button);
    if !preview && shared.missing() {
        return explain(t!("widgets-day"), t!("day-missing"), None);
    }
    let viewer = s.access.viewer;
    if !preview && (viewer || !enabled(s, id)) {
        let press: Press = Box::new(move |s| enable(s, id, true));
        let button = (!viewer).then_some((t!("day-turn-on"), press));
        return explain(t!("day-off"), &promise(&shared), button);
    }
    // Real times never show up in the editor or its screenshots.
    let sample;
    let time = if preview {
        sample = Time::sample();
        &sample
    } else {
        &*shared
    };
    let base = if item.w == 0 { USUAL } else { BASE };
    let mut p = Pen::new(item, w, h, base, 1.);
    let open = time.opened(id);
    View { time, sheet, open }.all(&mut p);
    p.done()
}

impl View<'_> {
    fn day(&self) -> Option<&Day> {
        self.time.day(self.open.back)
    }

    /// The program that somebody chose, unless it is gone.
    fn chosen(&self) -> Option<&Program> {
        self.day()?.find(self.open.program.as_deref()?)
    }

    /// Opens something else on this widget.
    fn show(&self, open: Open) -> impl Fn(&mut Deck) + 'static {
        let id = self.sheet.id;
        move |s| s.day.lock().unwrap().open(id, open.clone())
    }

    /// Chooses a program, or none again.
    fn choose(&self, program: Option<&str>) -> impl Fn(&mut Deck) + 'static {
        self.show(Open {
            back: self.open.back,
            program: program.map(str::to_owned),
        })
    }

    /// Today, yesterday, or the name of the day.
    fn name(&self) -> String {
        match self.open.back {
            0 => t!("dates-today").into(),
            1 => t!("dates-yesterday").into(),
            back => self.date(back, "%A"),
        }
    }

    fn date(&self, back: u32, pattern: &str) -> String {
        let day = self.time.date(back).and_time(chrono::NaiveTime::MIN);
        day.written(pattern)
    }

    fn all(&self, p: &mut Pen) {
        if p.w >= BESIDE {
            let left = (p.w * 0.32).clamp(370., 800.);
            let mut list = Pen::part(p, left, p.h);
            let head = if p.h > 400. { LEVEL } else { HEAD };
            self.list(&mut list, self.chosen(), head);
            p.add(list.done().absolute(0., 0.));
            let mut day = Pen::part(p, p.w - left - GAP, p.h);
            self.chart(&mut day, true);
            return p.add(day.done().absolute((left + GAP) * p.u, 0.));
        }
        if let Some(program) = self.chosen() {
            return self.page(p, program);
        }
        if p.h < LIST + GAP + DAY {
            return self.list(p, None, HEAD);
        }
        let high = (p.h * 0.45).clamp(DAY, 420.);
        let mut list = Pen::part(p, p.w, p.h - high - GAP);
        self.list(&mut list, None, HEAD);
        p.add(list.done().absolute(0., 0.));
        let mut day = Pen::part(p, p.w, high);
        self.chart(&mut day, true);
        p.add(day.done().absolute(0., (p.h - high) * p.u))
    }

    /// One program alone, where there is no room for it beside the list.
    fn page(&self, p: &mut Pen, program: &Program) {
        let b = Button {
            glyph: "left",
            name: t!("common-back"),
            fill: ink(0.32),
            key: "sheet-back",
        };
        self.sheet
            .button(p, [0., 0., 88., 88.], &b, self.choose(None));
        let room = p.w - 114.;
        entire(p, [110., 0., room, 56.], &program.name, 34., ink(1.));
        p.fit([110., 54., room, 38.], &length(program.seconds), 30., dim());
        let room = p.h - 104.;
        if room < 170. {
            // Without room for the day, the sentence below has the whole place.
            let area = [4., 104., p.w - 8., room];
            return entire(p, area, &self.before(&program.name), 32., ink(1.));
        }
        let mut day = Pen::part(p, p.w, room);
        self.chart(&mut day, false);
        p.add(day.done().absolute(0., 104. * p.u))
    }

    fn list(&self, p: &mut Pen, chosen: Option<&Program>, head: f32) {
        let day = self.day();
        let whole = day.map(Day::whole).filter(|seconds| *seconds >= 60);
        let whole = whole.map(length).unwrap_or_default();
        let room = pen::width(&whole, 36.) + 6.;
        p.right(
            [p.w - room - 4., 0., room, head - 12.],
            &whole,
            36.,
            ink(1.),
        );
        p.fit(
            [4., 0., p.w - room - 24., head - 12.],
            &self.name(),
            36.,
            ink(1.),
        );
        let all = day.map(Day::ranked).unwrap_or_default();
        if all.is_empty() {
            let area = [8., head, p.w - 16., p.h - head];
            let text = if self.open.back == 0 {
                t!("day-nothing")
            } else {
                t!("day-nothing-then")
            };
            entire(p, area, text, 32., dim());
            return;
        }
        self.sheet.list(p, head, "day", all.len(), |p, w, h, i| {
            let program = all[i];
            let here = chosen.is_some_and(|other| other.name == program.name);
            let press = self.choose((!here).then_some(program.name.as_str()));
            let key = format!("day-{}", program.name);
            let face = line(p, [w, h], program, here);
            self.sheet.touch(p, face, &program.name, &key, press)
        })
    }

    /// How long a program was in front on the day before.
    fn before(&self, name: &str) -> String {
        let yesterday = self.open.back == 0;
        let Some(day) = self.time.day(self.open.back + 1) else {
            return if yesterday {
                t!("day-yesterday-unknown").into()
            } else {
                t!("day-before-unknown").into()
            };
        };
        let seconds = day.find(name).map_or(0, |p| p.seconds);
        match (yesterday, seconds < 60) {
            (true, true) => t!("day-yesterday-none").into(),
            (false, true) => t!("day-before-none").into(),
            (true, false) => t!("day-yesterday", time = length(seconds)),
            (false, false) => t!("day-before", time = length(seconds)),
        }
    }

    /// The longest time without a break, and in which part of the day it was.
    fn longest(&self) -> String {
        let longest = self.day().and_then(|day| self.time.longest(day));
        let Some([from, to]) = longest else {
            return String::new();
        };
        let time = length((to - from) * 60);
        match u32::midpoint(from, to) / 60 {
            5..12 => t!("day-longest-morning", time = time),
            12..17 => t!("day-longest-afternoon", time = time),
            17..22 => t!("day-longest-evening", time = time),
            _ => t!("day-longest-night", time = time),
        }
    }
}

/// All of a text in this place, in smaller letters and more lines where it is long.
fn entire(p: &mut Pen, [x, y, w, h]: [f32; 4], text: &str, size: f32, c: Color) {
    const LINE: f32 = 1.14;
    let at = |part: f32| {
        let size = size * part;
        (size, pen::wrap_all(text, size * p.u, w * p.u))
    };
    let fits = |(size, lines): &(f32, Vec<String>)| lines.len() as f32 * size * LINE <= h;
    let mut sizes = [1., 0.92, 0.84, 0.76, 0.68, 0.6].into_iter().map(at);
    let (size, lines) = sizes.find(fits).unwrap_or_else(|| at(0.52));
    let line = size * LINE;
    let top = y + (h - line * lines.len() as f32) / 2.;
    for (i, text) in lines.iter().enumerate() {
        p.text([x, top + i as f32 * line, w + 2., line], text, size, c)
    }
}

/// One program in the list, with its colour and its time.
fn line(p: &Pen, [w, h]: [f32; 2], program: &Program, here: bool) -> El {
    let mut row = Pen::part(p, w, h);
    let fill = if here { 0.44 } else { 0.26 };
    row.fill([0., 0., w, h], 28., ink(fill));
    row.fill([24., (h - 36.) / 2., 36., 36.], 10., paint(program));
    let time = length(program.seconds);
    if w < 440. {
        // Below each other, so that the name has the whole width.
        let room = w - 80. - 16.;
        entire(
            &mut row,
            [80., 6., room, h - 48.],
            &program.name,
            31.,
            ink(1.),
        );
        row.fit([80., h - 44., room, 34.], &time, 27., dim())
    } else {
        let room = pen::width(&time, 32.) + 6.;
        row.right([w - room - 24., 0., room, h], &time, 32., ink(1.));
        let name = [80., 6., w - room - 24. - 80. - 16., h - 12.];
        entire(&mut row, name, &program.name, 32., ink(1.))
    }
    row.done().radius(28. * p.u)
}
