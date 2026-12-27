//! What several UniFi widgets are made of.
use super::*;
use chrono::{DateTime, Local, TimeZone};
use pen::light;

/// Below this height a widget shows only what matters most.
pub const SMALL: f32 = 430.;
const ROW: f32 = 96.;
const GAP: f32 = 10.;
/// The least width of a line in a list.
const COLUMN: f32 = 440.;
/// The shapes in the place of a list.
pub const LINES: bones::Rows = bones::Rows {
    high: ROW,
    gap: GAP,
    column: COLUMN,
    round: false,
};
/// How high the wide button at the bottom of a page is.
pub const WIDE: f32 = 108.;

pub fn red() -> Color {
    Color::srgb(if light() { 0xC4303A } else { 0xFF6B73 })
}

pub fn green() -> Color {
    Color::srgb(if light() { 0x1C7A48 } else { 0x7EE2A8 })
}

/// The line of what comes in, and the one of what goes out.
pub fn sky() -> Color {
    Color::srgb(if light() { 0x1F5FC0 } else { 0x7DB4FF })
}

pub fn orange() -> Color {
    Color::srgb(if light() { 0x9A4A00 } else { 0xFFAE70 })
}

/// For text that matters less.
pub fn dim() -> Color {
    ink(0.78)
}

pub fn white() -> Color {
    Color::srgb(0xFFFFFF)
}

/// Behind the icons of a list.
pub const BLUE: u32 = 0x1F62C8;
pub const TEAL: u32 = 0x0F7A6A;
pub const CYAN: u32 = 0x0F6A8A;
pub const BROWN: u32 = 0x8A5A00;
pub const RED: u32 = 0xA83246;

/// A light that is on, or something that takes away power for a moment.
pub fn warm() -> Color {
    Color::srgb(0x6B4A00)
}

pub struct Button<'a> {
    pub glyph: &'a str,
    pub name: &'a str,
    pub fill: Color,
    pub key: &'a str,
}

/// The front of a line: an icon on a tile, or the first letter of somebody.
#[derive(Clone)]
pub enum Front {
    Tile(&'static str, Color),
    Face(String, bool),
}

/// One line of a list.
pub struct Line {
    pub front: Front,
    pub name: String,
    pub about: String,
    /// Something at its end, such as a temperature.
    pub end: String,
    /// The colour behind the whole line, when it needs attention.
    pub alarm: Option<Color>,
    /// What a touch opens.
    pub to: Option<Open>,
    pub key: String,
}

impl View<'_> {
    /// Whether buttons are shown. Who only watches gets none.
    pub fn acts(&self) -> bool {
        !self.s.access.viewer
    }

    pub fn open(&self) -> Option<&Open> {
        self.t.open.get(&self.item.id).filter(|_| !self.still)
    }

    fn key(&self, key: &str) -> String {
        format!("{key}-{}", self.item.id)
    }

    pub fn touch(
        &self,
        p: &Pen,
        face: El,
        name: &str,
        key: &str,
        f: impl Fn(&mut Deck) + 'static,
    ) -> El {
        if self.still || !self.acts() {
            return face;
        }
        gesture(face.label(name.to_string()), p.u, f).key(self.key(key))
    }

    /// Opens something in this widget, or closes what is open.
    pub fn go(&self, to: Option<Open>) -> impl Fn(&mut Deck) + 'static {
        let id = self.item.id;
        move |s| {
            act(s, |hub| {
                match &to {
                    Some(to) => hub.unifi.open.insert(id, to.clone()),
                    None => hub.unifi.open.remove(&id),
                };
                // The answer of the console should show up at once.
                hub.busy = Some(std::time::Instant::now())
            })
        }
    }

    pub fn button(&self, p: &mut Pen, area: [f32; 4], b: &Button, f: impl Fn(&mut Deck) + 'static) {
        let face = face(p, area, b);
        let face = self.touch(p, face, b.name, b.key, f);
        p.add(face)
    }

    /// A button for something that takes others off the network for a moment.
    pub fn hold(&self, p: &mut Pen, area: [f32; 4], b: &Button, f: impl Fn(&mut Deck) + 'static) {
        let face = face(p, area, b).label(b.name.to_string());
        if self.still {
            return p.add(face);
        }
        let face = face.role("button").focusable(true);
        p.add(flair::hold(face, &self.key(b.key), 28. * p.u, f))
    }

    /// The title of a widget, or what just happened. Returns where the text at its end begins.
    pub fn head(&self, p: &mut Pen, name: &str, end: &str, color: Color) -> f32 {
        self.marked(p, name, end, color, "")
    }

    /// The same, with a symbol before the words at the end.
    pub fn marked(
        &self,
        p: &mut Pen,
        name: &str,
        end: &str,
        color: Color,
        glyph: &'static str,
    ) -> f32 {
        let w = if end.is_empty() {
            0.
        } else {
            (pen::width(end, 28.) + 6.).min(p.w * 0.5)
        };
        let left = p.w - w - 4.;
        p.right([left, 0., w, 52.], end, 28., color);
        let text = self.t.note.as_ref().map_or(name, |n| n.1.as_str());
        let left = if glyph.is_empty() { left } else { left - 42. };
        p.fit([4., 0., left - 16., 52.], text, 36., ink(1.));
        if !glyph.is_empty() {
            p.symbol([left, 10.], 32., glyph, pen::amber())
        }
        left
    }

    /// What was open before: a page may lead to another one.
    fn before(&self) -> Option<Open> {
        match self.open()? {
            Open::Block(mac) => Some(Open::Device(mac.clone())),
            Open::Device(mac) if self.item.kind == kinds::UNIFI_PORTS => {
                self.t.talk(mac)?.port.map(Open::Port)
            }
            _ => None,
        }
    }

    /// The top of a page that a touch opened, with the way back.
    pub fn page(&self, p: &mut Pen, name: &str, about: &str, end: &str) {
        let back = Button {
            glyph: "left",
            name: t!("common-back"),
            fill: ink(0.32),
            key: "unifi-back",
        };
        self.button(p, [0., 0., 88., 88.], &back, self.go(self.before()));
        let w = if end.is_empty() {
            0.
        } else {
            pen::width(end, 40.) + 8.
        };
        p.right([p.w - w - 4., 0., w, 88.], end, 40., ink(1.));
        let room = p.w - 110. - w - 12.;
        let about = self.t.note.as_ref().map_or(about, |n| n.1.as_str());
        if about.is_empty() {
            return p.fit([110., 0., room, 88.], name, 34., ink(1.));
        }
        p.fit([110., 2., room, 46.], name, 34., ink(1.));
        p.fit([110., 48., room, 38.], about, 26., dim())
    }

    /// The button at the bottom that asks Margo to tell something.
    pub fn tell(&self, p: &mut Pen, about: &str, name: &str) {
        let on = self.t.tells(about);
        let b = Button {
            glyph: if on { "check" } else { "bell" },
            name: if on { t!("unifi-will-tell") } else { name },
            fill: if on { blue() } else { ink(0.32) },
            key: "unifi-tell",
        };
        let about = about.to_owned();
        let area = [0., p.h - WIDE, p.w, WIDE];
        self.button(p, area, &b, move |s| {
            act(s, |hub| {
                hub.unifi.toggle_tell(&about);
                hub.keep_unifi()
            })
        })
    }

    /// Names with their values, as many as fit in between.
    /// One without a value still waits for it.
    pub fn facts(&self, p: &mut Pen, [top, bottom]: [f32; 2], all: &[(&str, String)]) {
        let most = ((bottom - top) / 44.).floor().max(0.) as usize;
        let all = &all[..all.len().min(most)];
        let step = ((bottom - top) / all.len().max(1) as f32).min(72.);
        let y = top + (bottom - top - step * all.len() as f32) / 2.;
        for (i, (name, value)) in all.iter().enumerate() {
            let y = y + i as f32 * step;
            let w = (pen::width(value, 34.) + 6.).min(p.w * 0.62);
            p.fit([4., y, p.w - w - 24., step], name, 30., dim());
            if value.is_empty() {
                self.wait(p, |p| p.bar([p.w - 84., y, 80., step], 34.));
                continue;
            }
            p.right([p.w - w - 4., y, w, step], value, 34., ink(1.))
        }
    }

    /// Lines from `top` on, in as many columns as fit. A finger scrolls to the rest.
    pub fn lines(&self, p: &mut Pen, top: f32, name: &str, all: &[Line]) {
        self.list(p, top, name, all.len(), |p, w, h, i| {
            let line = &all[i];
            let face = one(p, w, h, line);
            match &line.to {
                Some(to) => {
                    let go = self.go(Some(to.clone()));
                    self.touch(p, face, &line.name, &line.key, go)
                }
                None => face,
            }
        })
    }

    /// The same for lines that are drawn in their own way, from their width, height and number.
    pub fn list(
        &self,
        p: &mut Pen,
        top: f32,
        name: &str,
        count: usize,
        draw: impl Fn(&Pen, f32, f32, usize) -> El,
    ) {
        let room = p.h - top;
        let most = ((p.w + GAP) / (COLUMN + GAP)).floor().max(1.) as usize;
        let rows = |across: usize| count.div_ceil(across);
        let fits = |across: &usize| rows(*across) as f32 * (ROW + GAP) - GAP <= room;
        let across = (1..=most).find(fits).unwrap_or(most);
        let rows = rows(across);
        let h = row_height(room, rows);
        let w = (p.w - GAP * (across - 1) as f32) / across as f32;
        let whole = rows as f32 * (h + GAP) - GAP;
        let parts = (0..count).map(|i| {
            let x = (i % across) as f32 * (w + GAP);
            let y = (i / across) as f32 * (h + GAP);
            el().absolute(x * p.u, y * p.u).child(draw(p, w, h, i))
        });
        let parts = parts.collect();
        self.scroll(p, [top, whole], name, parts)
    }

    /// Parts from `top` on, `whole` high together. A finger scrolls where they need more.
    pub fn scroll(&self, p: &mut Pen, [top, whole]: [f32; 2], name: &str, parts: Vec<El>) {
        let room = p.h - top;
        let inside = el().size(p.w * p.u, whole * p.u).children(parts);
        let place = col().size(p.w * p.u, room * p.u);
        let place = if self.still || whole <= room {
            place.clip_rounded(28. * p.u)
        } else {
            place
                .scroll(rune::ScrollSpec::default())
                .scroll_edge_fade(40. * p.u)
        };
        p.add(
            el().absolute(0., top * p.u)
                .key(self.key(name))
                .child(place.child(inside)),
        )
    }

    /// A picture of a camera or a ring, with a word below while there is none.
    pub fn picture(&self, p: &mut Pen, [x, y, w, h]: [f32; 4], id: &str, radius: f32) {
        let place = p.area(x, y, w, h).clip_rounded(radius * p.u);
        if let Some(still) = self.t.stills.get(id) {
            return p.add(place.pixels_fit(still, rune::SurfaceFit::Fill));
        }
        // A camera sends one soon. A ring from before has none.
        let comes = self.t.camera(id).is_some_and(|c| c.online);
        if comes && !self.t.blind.contains(id) {
            self.wait(p, |p| p.bone([x, y, w, h], radius))
        } else {
            p.add(place.fill(ink(0.24)))
        }
        let size = (h * 0.3).min(72.);
        let at = [x + (w - size) / 2., y + (h - size) / 2.];
        p.symbol(at, size, "camera", ink(0.6))
    }

    /// A name on top of a picture, and what was noticed there.
    pub fn tag(p: &mut Pen, [x, bottom, most]: [f32; 3], name: &str, about: &str) {
        let first = pen::width(name, 28.) + 6.;
        let second = if about.is_empty() {
            0.
        } else {
            pen::width(about, 25.) + 18.
        };
        let whole = first + second + 36.;
        // The name is what counts.
        let (w, second) = if whole > most {
            ((first + 36.).min(most), 0.)
        } else {
            (whole, second)
        };
        let y = bottom - 56.;
        p.fill([x, y, w, 56.], 18., Color::srgb(0x101216).alpha(0.88));
        let area = [x + 18., y, (w - 32. - second).max(2.), 56.];
        let size = 28. * (area[2] / first).min(1.);
        p.plain(area, name, size, white(), pen::Side::Left);
        if second > 0. {
            let area = [x + w - second, y, second - 14., 56.];
            p.plain(area, about, 25., Color::srgb(0xC9CDD6), pen::Side::Left)
        }
    }
}

/// How high a line is. When not all fit, the last one is cut in half, which shows that there
/// are more.
fn row_height(room: f32, rows: usize) -> f32 {
    let step = ROW + GAP;
    if rows as f32 * step - GAP <= room {
        return ((room + GAP) / rows.max(1) as f32 - GAP).clamp(ROW, 118.);
    }
    let shown = (room / step).floor().max(1.) + 0.5;
    // The smallest widgets shrink it a little more.
    (room / shown - GAP).max(TOUCH / 0.85)
}

fn one(p: &Pen, w: f32, h: f32, line: &Line) -> El {
    let mut row = Pen::part(p, w, h);
    let x = if let Some(alarm) = line.alarm {
        row.fill([0., 0., w, h], 28., alarm.alpha(0.26));
        14.
    } else {
        2.
    };
    let d = (h - 18.).min(78.);
    front(&mut row, [x, (h - d) / 2.], d, &line.front);
    let mut end = w - 8.;
    if line.to.is_some() {
        end -= 34.;
        row.symbol([end + 4., (h - 28.) / 2.], 28., "right", dim())
    }
    if !line.end.is_empty() {
        let room = pen::width(&line.end, 36.) + 6.;
        end -= room;
        row.right([end, 0., room - 4., h], &line.end, 36., ink(1.));
        end -= 10.
    }
    let left = x + d + 22.;
    let area = |y, h| [left, y, end - left, h];
    if line.about.is_empty() {
        row.fit(area(0., h), &line.name, 31., ink(1.))
    } else {
        row.fit(area(h / 2. - 39., 42.), &line.name, 31., ink(1.));
        row.fit(area(h / 2. + 2., 34.), &line.about, 26., dim())
    }
    row.done().radius(28. * p.u)
}

pub fn front(p: &mut Pen, [x, y]: [f32; 2], d: f32, front: &Front) {
    match front {
        Front::Tile(glyph, fill) => {
            p.fill([x, y, d, d], d * 0.28, *fill);
            let size = d * 0.56;
            let at = [x + (d - size) / 2., y + (d - size) / 2.];
            p.symbol(at, size, glyph, pen::readable(*fill))
        }
        Front::Face(name, home) => {
            let letter: String = name.chars().take(1).flat_map(char::to_uppercase).collect();
            let area = [x, y, d, d];
            if *home {
                let hue = (name.bytes().map(u32::from).sum::<u32>() * 47 % 360) as f32;
                p.fill(area, d / 2., oklcha(0.47, 0.13, hue, 1.));
                p.plain(area, &letter, d * 0.42, white(), pen::Side::Middle)
            } else {
                dashes(p, area);
                p.middle(area, &letter, d * 0.42, dim())
            }
        }
    }
}

/// A ring of short lines, for somebody who is not there.
fn dashes(p: &mut Pen, [x, y, d, _]: [f32; 4]) {
    const COUNT: usize = 14;
    let r = d / 2. - 2.;
    let mut shape = Shape::new();
    for i in 0..COUNT {
        let at = |part: f32| {
            let a = (i as f32 + part) / COUNT as f32 * std::f32::consts::TAU;
            [(d / 2. + r * a.cos()) * p.u, (d / 2. + r * a.sin()) * p.u]
        };
        let points = [0., 0.2, 0.4, 0.6].map(at).to_vec();
        shape = shape.stroke_with(points, false, 3. * p.u, LineCap::Round, ink(0.6))
    }
    let place = canvas(shape).absolute(x * p.u, y * p.u);
    p.add(place.size(d * p.u, d * p.u))
}

/// A button without what it does.
pub fn face(p: &Pen, [x, y, w, h]: [f32; 4], b: &Button) -> El {
    let u = p.u;
    let color = themes::over(b.fill);
    let named = |room: f32| {
        let size = 30. * (room / (pen::width(b.name, 30.) + 2.)).clamp(0.6, 1.);
        rune::text(b.name.to_string())
            .font(studio::font(size * u, 600.))
            .color(color)
            .max_w(room * u)
            .truncate_fade()
    };
    let glyph = !b.glyph.is_empty();
    let inside = if glyph && w < 130. {
        icons::symbol(b.glyph, 40. * u, color)
    } else if glyph {
        row()
            .center()
            .gap(14. * u)
            .child(icons::symbol(b.glyph, 38. * u, color))
            .child(named(w - 76.))
    } else {
        named(w - 20.)
    };
    p.area(x, y, w, h)
        .center()
        .radius(28. * u)
        .fill(b.fill)
        .child(inside)
}

pub fn dot(p: &mut Pen, [x, middle]: [f32; 2], c: Color) {
    p.fill([x, middle - 9., 18., 18.], 9., c)
}

pub fn local(at: i64) -> DateTime<Local> {
    Local
        .timestamp_opt(at, 0)
        .single()
        .unwrap_or_else(|| DateTime::UNIX_EPOCH.into())
}

/// A moment in few words: today only its time, and longer ago its day.
pub fn when(at: i64) -> String {
    let (then, now) = (local(at), Local::now());
    let time = then.format("%H:%M");
    let days = (now.date_naive() - then.date_naive()).num_days();
    match days {
        ..=0 => time.to_string(),
        1 => t!("unifi-yesterday", time = time.to_string()),
        2..7 => {
            // It starts a line, and not every language writes days with a capital.
            let day = then.written("%A");
            let mut letters = day.chars();
            let first = letters.next().into_iter().flat_map(char::to_uppercase);
            format!("{}{} {time}", first.collect::<String>(), letters.as_str())
        }
        _ => then.written(t!("dates-day-month-short")),
    }
}

/// How long something goes on.
pub fn lasts(since: i64) -> String {
    match (now() - since).max(0) / 60 {
        m @ 0..60 => t!("common-minutes-short", count = m.max(1)),
        m @ 60..1440 => t!("common-hours-short", count = m / 60),
        m => t!("dates-days", count = m / 1440),
    }
}

/// How long ago something was.
pub fn ago(at: i64) -> String {
    if now() - at < 60 {
        t!("common-now").into()
    } else {
        t!("unifi-ago", time = lasts(at))
    }
}

pub fn percent(v: f32) -> String {
    format!("{} %", v.round())
}

/// What somebody or something is called.
pub fn called(c: &Client) -> &str {
    if c.name.is_empty() {
        t!("unifi-unknown")
    } else {
        &c.name
    }
}

/// An icon that fits the name of a device, as far as the name tells.
pub fn looks(name: &str) -> &'static str {
    let name = name.to_lowercase();
    let has = |words: &[&str]| words.iter().any(|w| name.contains(w));
    if has(&["phone", "telefon", "pixel", "galaxy", "mobil"]) {
        "phone"
    } else if has(&["camera", "kamera", "doorbell"]) {
        "camera"
    } else if has(&["speaker", "sonos", "højttaler", "homepod"]) {
        "speaker"
    } else {
        "monitor"
    }
}
