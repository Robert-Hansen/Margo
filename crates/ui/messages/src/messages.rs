//! What other programs tell: a list of the messages, and one of them large enough to read from
//! afar. It is off until somebody turns it on, because the messages are private.
mod samples;
#[cfg(test)]
mod tests;

pub use margo_ui_kit::messages::*;
pub use samples::*;

use super::*;
use controls::setting;
use pen::Pen;
use rune_kit::Kit;
use sheet::{Button, Front, Sheet, ago, dim, lasts};

/// What the widget is made for, in pixels of the display. Smaller ones shrink a little.
const BASE: [f32; 2] = [370., 300.];
/// The size that the library shows.
const USUAL: [f32; 2] = [560., 450.];
/// From this width on a message stands beside the list.
const BESIDE: f32 = 960.;
/// From this width on all buttons of a message have their names.
const NAMED: f32 = 760.;
const GAP: f32 = 36.;
const HEAD: f32 = 64.;
/// Sizes for the text of a message. The first one that fits is taken, and the last one scrolls.
const SIZES: [f32; 6] = [52., 46., 40., 36., 32., 29.];
const LINE: f32 = 1.36;

/// One widget while it is drawn.
struct View<'a> {
    m: &'a Messages,
    sheet: Sheet,
}

fn enabled(s: &Deck, id: u64) -> bool {
    s.work.config(id).is_some_and(|v| v.1 == 1)
}

fn enable(s: &mut Deck, id: u64, on: bool) {
    s.work.set(id, String::new(), on as u8);
    s.work.save();
    access::audit(s, "messages of other programs", on);
    watch(s)
}

/// Runs once a second on the controller.
pub fn watch(s: &Deck) {
    if shows::on() {
        return;
    }
    let on = |page: &Vec<layout::Widget>| {
        let mut mine = page.iter().filter(|r| r.kind == kinds::MESSAGES);
        mine.any(|r| enabled(s, r.id))
    };
    let mine = |r: &layout::Widget| r.kind == kinds::MESSAGES && enabled(s, r.id);
    let shown = s.active && !s.strip.still();
    let here = s.layouts.get(s.page);
    let here = here.is_some_and(|page| layout::seen(page).any(mine));
    let wanted = !s.access.viewer && s.layouts.iter().any(on);
    follow(&s.messages, wanted, shown && here)
}

type Press = Box<dyn Fn(&mut Deck)>;

/// The widget while it cannot show anything, with all of the reason.
fn page(
    item: layout::Widget,
    [w, h]: [f32; 2],
    sheet: &Sheet,
    [title, text]: [&str; 2],
    button: Option<(&'static str, Press)>,
) -> El {
    let mut p = Pen::new(item, w, h, BASE, 1.4);
    let inner = p.w - 16.;
    let high = if button.is_some() { 84. } else { 0. };
    let icon = if p.h > 330. { 74. } else { 0. };
    // The text gets smaller until everything has its place.
    let room = p.h - icon - 62. - high - 24.;
    let at = |size: f32| (size, wrap(text, size * p.u, inner.min(720.) * p.u));
    let whole = |size: f32, lines: usize| lines as f32 * size * LINE;
    let mut sizes = [32., 29., 26., 24., 22.].into_iter().map(at);
    let fits = sizes.find(|(size, lines)| whole(*size, lines.len()) <= room);
    let (size, lines) = fits.unwrap_or_else(|| at(20.));
    let body = whole(size, lines.len());
    let mut y = ((p.h - icon - 62. - body - high - 24.) / 2.).max(0.);
    if icon > 0. {
        p.symbol([(p.w - 56.) / 2., y], 56., "chat", ink(0.92));
        y += icon
    }
    p.middle([8., y, inner, 54.], title, 38., ink(1.));
    y += 62.;
    for (i, line) in lines.iter().enumerate() {
        let area = [8., y + i as f32 * size * LINE, inner, size * LINE];
        p.middle(area, line, size, dim())
    }
    if let Some((name, press)) = button {
        let w = inner.min(320.);
        let area = [(p.w - w) / 2., y + body + 24., w, high];
        let b = Button {
            glyph: "",
            name,
            fill: blue(),
            key: "messages-on",
        };
        sheet.button(&mut p, area, &b, press)
    }
    p.done()
}

pub fn draw(s: &Deck, item: layout::Widget, w: f32, h: f32, preview: bool) -> El {
    let id = item.id;
    let name = t!("widgets-messages");
    let shared = s.messages.lock().unwrap();
    let reach = shared.reach;
    if !preview && (reach == Reach::Missing || reach == Reach::Refused || !enabled(s, id)) {
        drop(shared);
        let sheet = Sheet::new(s, id, false);
        let page = |title, text, button| page(item, [w, h], &sheet, [title, text], button);
        if reach == Reach::Missing {
            return page(name, t!("messages-missing"), None);
        }
        if !enabled(s, id) {
            let press: Press = Box::new(move |s| enable(s, id, true));
            let button = Some((t!("messages-turn-on"), press));
            return page(t!("messages-off"), t!("messages-off-help"), button);
        }
        let press: Press = Box::new(|_| platform::notification_settings());
        let button = Some((t!("common-settings"), press));
        return page(name, t!("messages-refused"), button);
    }
    // Real messages never show up in the editor or its screenshots.
    let sample;
    let m = if preview {
        sample = Messages::sample();
        &sample
    } else {
        &*shared
    };
    let base = if item.w == 0 { USUAL } else { BASE };
    let mut p = Pen::new(item, w, h, base, 1.);
    let sheet = Sheet::new(s, id, preview);
    View { m, sheet }.all(&mut p);
    p.done()
}

fn change(f: impl Fn(&mut Messages) + 'static) -> impl Fn(&mut Deck) {
    move |s| f(&mut s.messages.lock().unwrap())
}

/// The words for how long it is quiet.
fn until(at: i64) -> String {
    use chrono::{Local, TimeZone};

    let at = Local.timestamp_opt(at, 0).single();
    let time = at.map(|at| at.written("%H:%M")).unwrap_or_default();
    t!("messages-quiet-until", time = time)
}

/// The lines of a text, broken inside a word only where it is longer than a line.
fn wrap(text: &str, size: f32, w: f32) -> Vec<String> {
    let mut lines = Vec::new();
    for part in text.lines().filter(|part| !part.trim().is_empty()) {
        for line in pen::wrap(part, size, w, usize::MAX) {
            let mut rest = line.as_str();
            while pen::width(rest, size) > w {
                let ends: Vec<_> = rest.char_indices().map(|(i, _)| i).skip(1).collect();
                let fits = ends.partition_point(|&end| pen::width(&rest[..end], size) <= w);
                let Some(&end) = ends.get(fits.max(1) - 1) else {
                    break;
                };
                lines.push(rest[..end].to_owned());
                rest = &rest[end..]
            }
            lines.push(rest.to_owned())
        }
    }
    lines
}

impl View<'_> {
    fn all(&self, p: &mut Pen) {
        let opened = self.m.opened(self.sheet.id);
        if p.w < BESIDE || self.m.list().is_empty() {
            return match opened {
                Some(m) => self.one(p, m, true),
                None => self.list(p, None, true),
            };
        }
        let shown = opened.or(self.m.newest());
        let left = (p.w * 0.36).clamp(400., 920.);
        let part = |p: &Pen, w: f32| Pen::part(p, w, p.h);
        let mut list = part(p, left);
        self.list(&mut list, shown, false);
        p.add(list.done().absolute(0., 0.));
        let mut one = part(p, p.w - left - GAP);
        let key = if let Some(m) = shown {
            self.one(&mut one, m, false);
            format!("message-{}", m.id)
        } else {
            self.calm(&mut one, 0.);
            "message-none".into()
        };
        // A new one fades in where the last one was.
        let one = flair::arrive(one.done().absolute((left + GAP) * p.u, 0.));
        p.add(one.key(self.sheet.key(&key)))
    }

    fn list(&self, p: &mut Pen, shown: Option<&Message>, alone: bool) {
        let all = self.m.list();
        let (end, color) = match (self.m.quiet(), self.m.fresh()) {
            (Some(at), _) => (until(at), pen::amber()),
            (None, 0) => (String::new(), dim()),
            (None, count) => (t!("messages-new", count = count), pen::amber()),
        };
        self.sheet.head(p, t!("widgets-messages"), &end, color, "");
        if all.is_empty() {
            // Beside the list, the other side says it.
            if alone {
                self.calm(p, HEAD)
            }
            return;
        }
        self.sheet
            .list(p, HEAD, "messages", all.len(), |p, w, h, i| {
                let m = &all[i];
                let here = shown.is_some_and(|other| other.id == m.id);
                let (widget, id) = (self.sheet.id, m.id);
                let open = change(move |all| all.open(widget, id));
                let key = format!("messages-open-{id}");
                self.sheet
                    .touch(p, line(p, w, h, m, here), &m.from, &key, open)
            })
    }

    /// Nothing to read, or nothing that may come up now.
    fn calm(&self, p: &mut Pen, top: f32) {
        let quiet = self.m.quiet();
        let high = if quiet.is_some() { 190. } else { 104. };
        let y = top + ((p.h - top - high) / 2.).max(0.);
        let words = quiet.map_or(t!("messages-none").to_owned(), until);
        p.middle([8., y, p.w - 16., 50.], &words, 36., ink(1.));
        if quiet.is_some() {
            let w = (p.w - 16.).min(420.);
            self.quieten(p, [(p.w - w) / 2., y + 72., w, 96.])
        } else {
            let area = [8., y + 54., p.w - 16., 64.];
            p.middle(area, t!("messages-none-help"), 28., dim())
        }
    }

    /// The button for an hour without news, or for the end of it.
    fn quieten(&self, p: &mut Pen, area: [f32; 4]) {
        let quiet = self.m.quiet().is_some();
        let (glyph, name) = if quiet {
            ("bell", t!("messages-tell"))
        } else {
            ("moon", t!("messages-quiet"))
        };
        let button = Button {
            glyph,
            name,
            fill: ink(0.32),
            key: "messages-quiet",
        };
        self.sheet.button(
            p,
            area,
            &button,
            change(move |all| if quiet { all.tell() } else { all.hush() }),
        )
    }

    /// One message with its buttons. Alone it also leads back to the list.
    fn one(&self, p: &mut Pen, m: &Message, alone: bool) {
        let top = if alone {
            let widget = self.sheet.id;
            let back = change(move |all| all.close(widget));
            let about = about(p, m, 26., p.w - 122.);
            self.sheet.page(p, &m.from, &about, "", back);
            100.
        } else {
            let d = (p.h * 0.16).clamp(84., 112.);
            sheet::front(p, [4., 0.], d, &Front::Face(m.from.clone(), true));
            let (x, w) = (d + 32., p.w - d - 36.);
            p.fit([x, d / 2. - 50., w, 54.], &m.from, 44., ink(1.));
            p.fit([x, d / 2. + 6., w, 40.], &about(p, m, 29., w), 29., dim());
            d + 22.
        };
        // A small widget has smaller buttons, but never smaller than a finger needs.
        let high = (p.h * 0.18).clamp(sheet::TOUCH / 0.85, 116.);
        let bottom = p.h - high;
        // A name that the top has no room for stands before the text.
        let room = if alone { p.w - 122. } else { p.w - top - 14. };
        let size = if alone { 34. } else { 44. };
        let text = if pen::width(&m.from, size * p.u) * 0.78 > room * p.u {
            format!("{}\n{}", m.from, m.text)
        } else {
            m.text.clone()
        };
        self.text(p, [top, bottom - 14.], m.id, &text);
        self.buttons(p, [bottom, high], m)
    }

    /// The whole text, as large as it fits.
    fn text(&self, p: &mut Pen, [top, bottom]: [f32; 2], id: u32, text: &str) {
        let (w, room) = (p.w - 16., bottom - top);
        let at = |size: f32| (size, wrap(text, size * p.u, w * p.u));
        let whole = |(size, lines): &(f32, Vec<String>)| lines.len() as f32 * size * LINE;
        // A short line in huge letters would look like a poster.
        let from = SIZES.partition_point(|size| *size > p.w / 11.);
        let mut sizes = SIZES[from.min(SIZES.len() - 1)..].iter().map(|s| at(*s));
        let fits = sizes.find(|found| whole(found) <= room);
        let found = fits.unwrap_or_else(|| at(SIZES[SIZES.len() - 1]));
        let high = whole(&found);
        let (size, lines) = found;
        let font = studio::font(size * p.u, 500.);
        let lines = lines.into_iter().enumerate().map(|(i, line)| {
            let text = rune::text(line).font(font).color(ink(1.));
            text.absolute(8. * p.u, i as f32 * size * LINE * p.u)
        });
        let lines = lines.collect();
        let mut part = Pen::part(p, p.w, room);
        let key = format!("messages-text-{id}");
        self.sheet.scroll(&mut part, [0., high], &key, lines);
        p.add(part.done().absolute(0., top * p.u))
    }

    fn buttons(&self, p: &mut Pen, [y, h]: [f32; 2], m: &Message) {
        const SPACE: f32 = 14.;
        const SMALL: f32 = 104.;
        let opens = !m.opens.is_empty();
        let (done, quiet) = if p.w >= NAMED {
            // The last one has the longest name.
            let part = (p.w - SPACE * 2.) / 3.3;
            let done = if opens { part } else { part * 2. + SPACE };
            (done, part * 1.3)
        } else if opens {
            (SMALL, SMALL)
        } else {
            (p.w - SMALL - SPACE, SMALL)
        };
        let mut x = 0.;
        if opens {
            let w = p.w - done - quiet - SPACE * 2.;
            let long = t!("messages-open", app = m.app);
            // Which program it is stands above already.
            let name = if m.app.is_empty() || pen::width(&long, 30. * p.u) * 0.75 > (w - 24.) * p.u
            {
                t!("common-open")
            } else {
                &long
            };
            let button = Button {
                glyph: if w > 300. { "out" } else { "" },
                name,
                fill: blue(),
                key: "messages-app",
            };
            let app = m.opens.clone();
            let press = move |_: &mut Deck| platform::open_app(&app);
            self.sheet.button(p, [x, y, w, h], &button, press);
            x += w + SPACE
        }
        let button = Button {
            glyph: "check",
            name: t!("common-done"),
            fill: ink(0.32),
            key: "messages-done",
        };
        let id = m.id;
        let press = change(move |all| all.finish(id));
        self.sheet.button(p, [x, y, done, h], &button, press);
        x += done + SPACE;
        self.quieten(p, [x, y, p.w - x, h])
    }
}

/// Which program it comes from and how long ago, in as many words as there is room for.
fn about(p: &Pen, m: &Message, size: f32, room: f32) -> String {
    let ago = ago(m.at);
    if m.app.is_empty() || m.app == m.from {
        return ago;
    }
    let all = [
        format!("{} · {ago}", m.app),
        format!("{} · {}", m.app, age(m.at)),
        m.app.clone(),
    ];
    let fits = |text: &String| pen::width(text, size * p.u) * 0.78 <= room * p.u;
    let [first, short, app] = all;
    [first, short].into_iter().find(fits).unwrap_or(app)
}

fn age(at: i64) -> String {
    if now() - at < 60 {
        t!("common-now").into()
    } else {
        lasts(at)
    }
}

/// One message in the list: who, which program and how long ago.
fn line(p: &Pen, w: f32, h: f32, m: &Message, here: bool) -> El {
    let mut row = Pen::part(p, w, h);
    if here {
        row.fill([0., 0., w, h], 28., blue().alpha(0.26))
    }
    let d = (h - 18.).min(82.);
    let face = Front::Face(m.from.clone(), true);
    sheet::front(&mut row, [12., (h - d) / 2.], d, &face);
    let age = age(m.at);
    let room = pen::width(&age, 27.) + 8.;
    let mut end = w - 16. - room;
    row.right([end, 0., room, h], &age, 27., dim());
    if m.fresh {
        end -= 34.;
        sheet::dot(&mut row, [end + 8., h / 2.], pen::amber())
    }
    let left = 12. + d + 20.;
    let area = |y, h| [left, y, end - left - 12., h];
    if m.app.is_empty() || m.app == m.from {
        row.fit(area(0., h), &m.from, 32., ink(1.))
    } else {
        row.fit(area(h / 2. - 41., 44.), &m.from, 32., ink(1.));
        row.fit(area(h / 2. + 3., 34.), &m.app, 26., dim())
    }
    row.done().radius(28. * p.u)
}

pub fn settings(s: &Deck, id: u64, k: &Kit) -> El {
    let on = enabled(s, id);
    let toggle = controls::toggle(t!("messages-show"), on)
        .on_toggle(move |s: &mut Deck| {
            enable(s, id, !on);
            save(s)
        })
        .build(k)
        .key("messages-toggle");
    setting(t!("messages-show"), t!("messages-help"), toggle)
}
