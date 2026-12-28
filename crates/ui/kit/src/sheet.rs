//! What the widgets with lists, pages and buttons are made of.
use super::*;
use pen::{Pen, light};
use rune::{LineCap, Shape, canvas};

/// The smallest side of something to touch, in pixels of the display.
pub const TOUCH: f32 = 68.;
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
/// The height of a line of an explanation, for letters of one pixel.
const EXPLAIN: f32 = 1.36;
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

/// What a button does.
pub type Press = Box<dyn Fn(&mut Deck)>;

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
pub struct Line<T> {
    pub front: Front,
    pub name: String,
    pub about: String,
    /// Something at its end, such as a temperature.
    pub end: String,
    /// The colour behind the whole line, when it needs attention.
    pub alarm: Option<Color>,
    /// What a touch opens.
    pub to: Option<T>,
    pub key: String,
}

/// One widget while it is drawn, and what its buttons need to know.
#[derive(Clone, Copy)]
pub struct Sheet {
    pub id: u64,
    /// A picture of the widget, which nobody can touch.
    pub still: bool,
    /// Who only watches gets no buttons.
    pub viewer: bool,
}

impl Sheet {
    pub fn new(s: &Deck, id: u64, still: bool) -> Self {
        Self {
            id,
            still,
            viewer: s.access.viewer,
        }
    }

    /// Whether buttons are shown.
    pub fn acts(&self) -> bool {
        !self.viewer
    }

    pub fn key(&self, key: &str) -> String {
        format!("{key}-{}", self.id)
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

    /// The widget while it cannot show anything, with all of the reason.
    pub fn explain(
        &self,
        item: layout::Widget,
        [w, h]: [f32; 2],
        glyph: &str,
        [title, text]: [&str; 2],
        button: Option<(&'static str, Press)>,
    ) -> El {
        let mut p = Pen::new(item, w, h, [370., 300.], 1.4);
        let inner = p.w - 16.;
        let high = if button.is_some() { 84. } else { 0. };
        let icon = if p.h > 330. { 74. } else { 0. };
        // The text gets smaller until everything has its place.
        let room = p.h - icon - 62. - high - 24.;
        let at = |size: f32| (size, pen::wrap_all(text, size * p.u, inner.min(720.) * p.u));
        let whole = |size: f32, lines: usize| lines as f32 * size * EXPLAIN;
        let mut sizes = [32., 29., 26., 24., 22.].into_iter().map(at);
        let fits = sizes.find(|(size, lines)| whole(*size, lines.len()) <= room);
        let (size, lines) = fits.unwrap_or_else(|| at(20.));
        let body = whole(size, lines.len());
        let mut y = ((p.h - icon - 62. - body - high - 24.) / 2.).max(0.);
        if icon > 0. {
            p.symbol([(p.w - 56.) / 2., y], 56., glyph, ink(0.92));
            y += icon
        }
        p.middle([8., y, inner, 54.], title, 38., ink(1.));
        y += 62.;
        for (i, line) in lines.iter().enumerate() {
            let area = [8., y + i as f32 * size * EXPLAIN, inner, size * EXPLAIN];
            p.middle(area, line, size, dim())
        }
        if let Some((name, press)) = button {
            let w = inner.min(320.);
            let area = [(p.w - w) / 2., y + body + 24., w, high];
            let b = Button {
                glyph: "",
                name,
                fill: blue(),
                key: "sheet-on",
            };
            self.button(&mut p, area, &b, press)
        }
        p.done()
    }

    /// The title of a widget, and words at its end after a symbol. Returns where those begin.
    pub fn head(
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
        let left = if glyph.is_empty() { left } else { left - 42. };
        p.fit([4., 0., left - 16., 52.], name, 36., ink(1.));
        if !glyph.is_empty() {
            p.symbol([left, 10.], 32., glyph, pen::amber())
        }
        left
    }

    /// The top of a page that a touch opened, with the way back.
    pub fn page(
        &self,
        p: &mut Pen,
        name: &str,
        about: &str,
        end: &str,
        back: impl Fn(&mut Deck) + 'static,
    ) {
        let b = Button {
            glyph: "left",
            name: t!("common-back"),
            fill: ink(0.32),
            key: "sheet-back",
        };
        self.button(p, [0., 0., 88., 88.], &b, back);
        let w = if end.is_empty() {
            0.
        } else {
            pen::width(end, 40.) + 8.
        };
        p.right([p.w - w - 4., 0., w, 88.], end, 40., ink(1.));
        let room = p.w - 110. - w - 12.;
        if about.is_empty() {
            return p.fit([110., 0., room, 88.], name, 34., ink(1.));
        }
        p.fit([110., 2., room, 46.], name, 34., ink(1.));
        p.fit([110., 48., room, 38.], about, 26., dim())
    }

    /// Lines from `top` on, in as many columns as fit. A finger scrolls to the rest.
    pub fn lines<T, F: Fn(&mut Deck) + 'static>(
        &self,
        p: &mut Pen,
        top: f32,
        name: &str,
        all: &[Line<T>],
        open: impl Fn(&T) -> F,
    ) {
        self.list(p, top, name, all.len(), |p, w, h, i| {
            let line = &all[i];
            let face = one(p, w, h, line);
            match &line.to {
                Some(to) => self.touch(p, face, &line.name, &line.key, open(to)),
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
    pub fn scroll(&self, p: &mut Pen, area: [f32; 2], name: &str, parts: Vec<El>) {
        self.scroll_with(p, area, name, parts, |place| place)
    }

    /// The same, where `more` can listen to what a finger does.
    pub fn scroll_with(
        &self,
        p: &mut Pen,
        [top, whole]: [f32; 2],
        name: &str,
        parts: Vec<El>,
        more: impl FnOnce(El) -> El,
    ) {
        let room = p.h - top;
        let inside = el().size(p.w * p.u, whole * p.u).children(parts);
        let place = col().size(p.w * p.u, room * p.u);
        let place = if self.still || whole <= room {
            place.clip_rounded(28. * p.u)
        } else {
            let place = place
                .scroll(rune::ScrollSpec::default())
                .scroll_edge_fade(40. * p.u);
            more(place)
        };
        p.add(
            el().absolute(0., top * p.u)
                .key(self.key(name))
                .child(place.child(inside)),
        )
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

fn one<T>(p: &Pen, w: f32, h: f32, line: &Line<T>) -> El {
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

/// Seconds since 1970.
fn now() -> i64 {
    chrono::Local::now().timestamp()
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
        t!("common-ago", time = lasts(at))
    }
}
