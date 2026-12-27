//! What several Twitch widgets are made of.
use super::*;

/// The red of something that is live.
pub fn red() -> Color {
    Color::srgb(if light() { 0xC4303A } else { 0xFF6B73 })
}

/// For text that matters less.
pub fn dim() -> Color {
    ink(0.78)
}

/// The accent where it is text or a line. The plain one is too dark for that.
pub fn mark() -> Color {
    themes::accent().unwrap_or_else(|| oklcha(0.77, 0.14, 295., 1.))
}

pub fn white() -> Color {
    Color::srgb(0xFFFFFF)
}

/// A colour of its own for everybody who has none.
fn hue(id: &str) -> f32 {
    (id.bytes().map(u32::from).sum::<u32>() * 47 % 360) as f32
}

/// The colour of a name in a chat, light or dark enough to be read.
pub fn name_color(line: &Line) -> Color {
    let own = line.color.strip_prefix('#');
    let own = own.and_then(|c| u32::from_str_radix(c, 16).ok());
    let mut color = own.map_or_else(|| oklcha(0.75, 0.13, hue(&line.name), 1.), Color::srgb);
    let ground = pen::solid(ink(0.17));
    for _ in 0..20 {
        if themes::contrast(color, ground) >= 4.6 {
            break;
        }
        color = pen::mix(color, pen::solid(ink(1.)), 0.12)
    }
    color
}

pub struct Button<'a> {
    pub glyph: &'a str,
    pub name: &'a str,
    pub fill: Color,
    pub key: String,
}

/// A channel in a list to choose from.
pub struct Row<'a> {
    pub to: &'a Channel,
    /// The line below its name.
    pub about: &'a str,
    /// The one that is open now.
    pub on: bool,
}

impl View<'_> {
    /// Whether buttons are shown. Who only watches gets none.
    pub fn acts(&self) -> bool {
        !self.s.access.viewer
    }

    /// Draws the shapes of what is on its way. Without a connection nothing is, so they rest.
    pub fn wait(&self, p: &mut Pen, draw: impl FnOnce(&mut Pen)) {
        p.waiting(self.t.ready() && !self.still, draw)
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
        gesture(face.label(name.to_string()), p.u, f).key(format!("{key}-{}", self.item.id))
    }

    pub fn button(&self, p: &mut Pen, area: [f32; 4], b: &Button, f: impl Fn(&mut Deck) + 'static) {
        let face = face(p, area, b);
        let face = self.touch(p, face, b.name, &b.key, f);
        p.add(face)
    }

    /// The title of a widget, or what just happened. Returns what is left of the line.
    pub fn head(&self, p: &mut Pen, name: &str, taken: f32) {
        let text = self.t.note.as_ref().map_or(name, |n| n.1.as_str());
        p.fit([4., 0., p.w - taken - 8., 48.], text, 36., ink(1.))
    }

    /// The same after a red dot.
    pub fn live_head(&self, p: &mut Pen, name: &str, taken: f32) {
        dot(p, 4., 24.);
        let text = self.t.note.as_ref().map_or(name, |n| n.1.as_str());
        p.fit([38., 0., p.w - taken - 42., 48.], text, 36., ink(1.))
    }

    pub fn face(&self, p: &mut Pen, [x, y]: [f32; 2], d: f32, id: &str, name: &str, on: bool) {
        let base = p.area(x, y, d, d).clip_rounded(d / 2. * p.u);
        let face = if let Some(picture) = self.t.faces.get(id) {
            let face = base.pixels_fit(picture, rune::SurfaceFit::Fill);
            if on { face } else { face.opacity(0.55) }
        } else {
            let letter: String = name.chars().take(1).flat_map(char::to_uppercase).collect();
            let fill = if on {
                oklcha(0.5, 0.12, hue(id), 1.)
            } else {
                oklcha(0.4, 0.01, 280., 1.)
            };
            let font = studio::font(d * 0.42 * p.u, 700.);
            base.center()
                .fill(fill)
                .child(rune::text(letter).font(font).color(white()))
        };
        p.add(face)
    }

    /// Live channels to choose from, in as many columns as fit. A finger scrolls to the rest.
    pub fn channels(
        &self,
        p: &mut Pen,
        all: &[&Channel],
        key: &str,
        choose: impl Fn(&mut Deck, &Channel) + Clone + 'static,
    ) {
        let mut rows = Vec::new();
        for to in all {
            let (about, on) = (to.game.as_str(), false);
            rows.push(Row { to, about, on })
        }
        self.rows(p, &rows, [HEAD, p.h - HEAD], key, choose);
    }

    /// The same for a part of the widget. Returns how high all of them are.
    pub fn rows(
        &self,
        p: &mut Pen,
        all: &[Row],
        [top, room]: [f32; 2],
        key: &str,
        choose: impl Fn(&mut Deck, &Channel) + Clone + 'static,
    ) -> f32 {
        let most = ((p.w + ROW_GAP) / (COLUMN + ROW_GAP)).floor().max(1.) as usize;
        // No more columns than it takes to show all of them.
        let rows = |across: usize| all.len().div_ceil(across);
        let fits = |across: &usize| rows(*across) as f32 * (ROW + ROW_GAP) - ROW_GAP <= room;
        let across = (1..=most).find(fits).unwrap_or(most);
        let rows = rows(across);
        let h = row_height(room, rows);
        let w = (p.w - ROW_GAP * (across - 1) as f32) / across as f32;
        let whole = rows as f32 * (h + ROW_GAP) - ROW_GAP;
        let mut parts = Vec::new();
        for (i, r) in all.iter().enumerate() {
            let c = r.to;
            let x = (i % across) as f32 * (w + ROW_GAP);
            let y = (i / across) as f32 * (h + ROW_GAP);
            let row = self.channel(p, w, h, r);
            let (choose, to) = (choose.clone(), c.clone());
            let row = self.touch(p, row, &c.name, &format!("{key}-{}", c.login), move |s| {
                choose(s, &to)
            });
            parts.push(el().absolute(x * p.u, y * p.u).child(row))
        }
        self.list(p, key, [top, room], whole, parts);
        whole
    }

    /// Parts below each other in the place of a widget from `top` on. They scroll where they
    /// need more than its height.
    pub fn list(&self, p: &mut Pen, key: &str, [top, high]: [f32; 2], whole: f32, parts: Vec<El>) {
        let inside = el().size(p.w * p.u, whole * p.u).children(parts);
        let place = col().size(p.w * p.u, high * p.u);
        let place = if self.still || whole <= high {
            place.clip_rounded(28. * p.u)
        } else {
            place
                .scroll(rune::ScrollSpec::default())
                .scroll_edge_fade(40. * p.u)
        };
        p.add(
            el().absolute(0., top * p.u)
                .key(format!("{key}-list-{}", self.item.id))
                .child(place.child(inside)),
        )
    }

    fn channel(&self, p: &Pen, w: f32, h: f32, r: &Row) -> El {
        let c = r.to;
        let mut row = Pen::part(p, w, h);
        let fill = if r.on { ink(0.38) } else { ink(0.235) };
        row.fill([0., 0., w, h], 28., fill);
        let d = (h - 24.).min(84.);
        let live = c.since.is_some();
        let bright = live || c.id == self.t.me.id;
        self.face(&mut row, [14., (h - d) / 2.], d, &c.id, &c.name, bright);
        let mut end = w - 20.;
        if live {
            end = viewers(&mut row, end, 0., h, c.viewers) - 14.
        }
        if r.on {
            row.symbol([end - 34., (h - 34.) / 2.], 34., "check", ink(1.));
            end -= 48.
        }
        let x = d + 32.;
        let area = |y, h| [x, y, end - x, h];
        if r.about.is_empty() {
            row.fit(area(0., h), &c.name, 30., ink(1.))
        } else {
            row.fit(area(h / 2. - 38., 40.), &c.name, 30., ink(1.));
            row.fit(area(h / 2., 34.), r.about, 26., dim())
        }
        row.done().radius(28. * p.u)
    }
}

/// How high a channel is. When not all fit, the last one is cut in half, which shows that
/// there are more.
fn row_height(room: f32, rows: usize) -> f32 {
    let step = ROW + ROW_GAP;
    if rows as f32 * step - ROW_GAP <= room {
        return ((room + ROW_GAP) / rows.max(1) as f32 - ROW_GAP).clamp(ROW, 116.);
    }
    let shown = (room / step).floor().max(1.) + 0.5;
    // The smallest widgets shrink it a little more.
    (room / shown - ROW_GAP).max(TOUCH / 0.85)
}

const ROW: f32 = 92.;
const ROW_GAP: f32 = 10.;
/// The shapes in the place of a list.
pub const ROWS: bones::Rows = bones::Rows {
    high: ROW,
    gap: ROW_GAP,
    column: COLUMN,
    round: true,
};
/// The least width of a channel with its name, game and viewers.
const COLUMN: f32 = 400.;

/// A button without what it does.
pub fn face(p: &Pen, [x, y, w, h]: [f32; 4], b: &Button) -> El {
    let u = p.u;
    let color = themes::over(b.fill);
    let glyph = !b.glyph.is_empty();
    let named = |size: f32, room: f32| {
        let size = size * (room / (width(b.name, size) + 2.)).clamp(0.6, 1.);
        rune::text(b.name.to_string())
            .font(studio::font(size * u, 600.))
            .color(color)
            .max_w(room * u)
            .truncate_fade()
    };
    let base = p
        .area(x, y, w, h)
        .center()
        .radius(28. * u)
        .fill(b.fill)
        .child(match (glyph, b.name.is_empty() || w < 120.) {
            (true, true) => icons::symbol(b.glyph, 42. * u, color),
            (true, false) if h >= 120. => col()
                .center()
                .gap(8. * u)
                .child(icons::symbol(b.glyph, 42. * u, color))
                .child(named(29., w - 20.)),
            (true, false) => row()
                .center()
                .gap(14. * u)
                .child(icons::symbol(b.glyph, 40. * u, color))
                .child(named(30., w - 78.)),
            _ => named(30., w - 20.),
        });
    base.label(b.name.to_string())
}

pub fn dot(p: &mut Pen, x: f32, middle: f32) {
    p.fill([x, middle - 10., 20., 20.], 10., red())
}

/// A ring around a picture, with a little room between them.
pub fn ring(p: &mut Pen, [x, y]: [f32; 2], d: f32, c: Color) {
    let area = p.area(x - 11., y - 11., d + 22., d + 22.);
    p.add(area.radius((d / 2. + 11.) * p.u).border(5. * p.u, c))
}

/// An eye and how many watch, up to `right`. Returns where it starts.
pub fn viewers(p: &mut Pen, right: f32, y: f32, h: f32, count: u64) -> f32 {
    let text = short(count);
    let w = width(&text, 30.) + 4.;
    let x = right - w;
    p.right([x, y, w, h], &text, 30., ink(1.));
    p.symbol([x - 46., y + (h - 36.) / 2.], 36., "eye", dim());
    x - 46.
}

/// Splits the text of a message into lines. The name takes `first` of the first one.
pub fn flow(text: &str, size: f32, first: f32, w: f32) -> Vec<String> {
    let mut lines = vec![String::new()];
    for word in text.split_whitespace() {
        let room = |lines: &Vec<String>| if lines.len() == 1 { w - first } else { w };
        let line = lines.last_mut().expect("one line at least");
        let longer = if line.is_empty() {
            word.to_owned()
        } else {
            format!("{line} {word}")
        };
        let most = if lines.len() == 1 { w - first } else { w };
        if width(&longer, size) <= most {
            *lines.last_mut().expect("the same") = longer;
            continue;
        }
        if width(word, size) <= w {
            lines.push(word.into());
            continue;
        }
        // A word longer than a line, such as an address, breaks anywhere.
        for c in word.chars() {
            let line = lines.last().expect("the same");
            if width(&format!("{line}{c}"), size) > room(&lines) {
                lines.push(String::new())
            }
            lines.last_mut().expect("the same").push(c)
        }
    }
    lines
}

/// How long ago something was, in one short word.
pub fn ago(at: i64) -> String {
    match (now() - at).max(0) / 60 {
        0 => t!("common-now").into(),
        m @ 1..60 => t!("common-minutes-short", count = m),
        m @ 60..1440 => t!("common-hours-short", count = m / 60),
        m => t!("dates-days", count = m / 1440),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_long_message_keeps_every_letter() {
        let text = "look at https://example.com/a/very/long/address/without/any/room now";
        let lines = flow(text, 32., 80., 300.);
        assert!(lines.len() > 3);
        assert!(lines.iter().skip(1).all(|l| width(l, 32.) <= 300.));
        let plain = |t: &str| t.replace(' ', "");
        assert_eq!(plain(&lines.concat()), plain(text));
    }

    #[test]
    fn names_can_be_read() {
        for color in ["#0000FF", "#000000", "#FFFFFF", "", "blue"] {
            let line = Line {
                name: "a".into(),
                color: color.into(),
                ..Default::default()
            };
            let ground = pen::solid(ink(0.17));
            assert!(
                themes::contrast(name_color(&line), ground) >= 4.5,
                "{color}"
            );
        }
    }
}
