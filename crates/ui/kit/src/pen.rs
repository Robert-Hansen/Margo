//! Draws widgets in pixels of the display, with text that fits and colours that can be read.
use super::*;

/// How small a line gets, as a part of its size, before it takes two lines.
const SMALL: f32 = 0.78;
/// And how small when there is no room for them, before the end of it fades out.
const LEAST: f32 = 0.45;

#[derive(Clone, Copy)]
pub enum Side {
    Left,
    Middle,
    Right,
}

/// Draws in pixels of the display, whatever the size on the screen is.
pub struct Pen {
    pub u: f32,
    pub w: f32,
    pub h: f32,
    el: El,
}

impl Pen {
    /// Things are as large as they are at `base`, and up to `most` times larger with more room.
    pub fn new(item: layout::Widget, w: f32, h: f32, base: [f32; 2], most: f32) -> Self {
        let [pw, ph] = item.size();
        let scale = (w / pw.max(1.)).min(h / ph.max(1.));
        let grown = (pw / base[0]).min(ph / base[1]).clamp(0.85, most);
        // Samples in the library have no size on the display, so they show the smallest one.
        let u = if item.cells()[2] < 1. {
            (w / base[0]).min(h / base[1])
        } else {
            scale * grown
        }
        .max(0.01);
        Self {
            u,
            w: w / u,
            h: h / u,
            el: el().size(w, h),
        }
    }

    /// A place of this size in pixels of the display, of which each is `u` on the screen.
    pub fn at(u: f32, w: f32, h: f32) -> Self {
        Self {
            u,
            w,
            h,
            el: el().size(w * u, h * u),
        }
    }

    /// A part of it with a place of its own.
    pub fn part(whole: &Pen, w: f32, h: f32) -> Self {
        Self::at(whole.u, w, h)
    }

    pub fn done(self) -> El {
        self.el
    }

    pub fn add(&mut self, child: El) {
        self.el = std::mem::replace(&mut self.el, el()).child(child)
    }

    pub fn area(&self, x: f32, y: f32, w: f32, h: f32) -> El {
        let u = self.u;
        el().absolute(x * u, y * u)
            .size(w.max(0.) * u, h.max(0.) * u)
    }

    pub fn fill(&mut self, [x, y, w, h]: [f32; 4], radius: f32, c: Color) {
        let radius = radius.min(w / 2.).min(h / 2.).max(0.);
        self.add(self.area(x, y, w, h).radius(radius * self.u).fill(c))
    }

    pub fn place(&mut self, [x, y, w, h]: [f32; 4], side: Side, child: El) {
        let u = self.u;
        let line = row()
            .absolute(x * u, y * u)
            .size(w.max(0.) * u, h.max(0.) * u)
            .center_y();
        self.add(
            match side {
                Side::Left => line,
                Side::Middle => line.justify_center(),
                Side::Right => line.justify_end(),
            }
            .child(child),
        )
    }

    pub fn text(&mut self, area: [f32; 4], text: &str, size: f32, c: Color) {
        self.sized(area, text, size, c, Side::Left)
    }

    /// Text that gets smaller before anything of it is lost.
    pub fn fit(&mut self, area: [f32; 4], text: &str, size: f32, c: Color) {
        self.sized(area, text, size, c, Side::Left)
    }

    pub fn right(&mut self, area: [f32; 4], text: &str, size: f32, c: Color) {
        self.sized(area, text, size, c, Side::Right)
    }

    pub fn middle(&mut self, area: [f32; 4], text: &str, size: f32, c: Color) {
        self.sized(area, text, size, c, Side::Middle)
    }

    /// How wide text is. Many fonts have relatively wider letters in small sizes, so it is
    /// measured as large as it is drawn.
    fn width(&self, text: &str, size: f32) -> f32 {
        width(text, size * self.u) / self.u
    }

    fn wrap(&self, text: &str, size: f32, w: f32, most: usize) -> Vec<String> {
        wrap(text, size * self.u, w * self.u, most)
    }

    /// The size at which all of a line has room, if that is not less than this part of `size`.
    fn whole(&self, text: &str, size: f32, w: f32, least: f32) -> Option<f32> {
        let wide = self.width(text, size);
        if wide <= w {
            return Some(size);
        }
        if wide * least > w {
            return None;
        }
        let size = size * (w / wide) * 0.985;
        // Smaller letters may be relatively wider.
        Some(size * (w / self.width(text, size)).min(1.))
    }

    pub fn sized(&mut self, area: [f32; 4], text: &str, size: f32, c: Color, side: Side) {
        let [x, y, w, h] = area;
        if w <= 1. || text.is_empty() {
            return;
        }
        let small = size * SMALL;
        if let Some(size) = self.whole(text, size, w, SMALL) {
            return self.place(area, side, label(text, size * self.u, c));
        }
        // Then it takes two lines, where there is room for them.
        let lines = if h >= small * 2.2 {
            self.wrap(text, small, w, 2)
        } else {
            Vec::new()
        };
        if lines.len() == 2 && lines.iter().all(|l| self.width(l, small) <= w) {
            let line = small * 1.15;
            let top = y + (h - line * 2.) / 2.;
            for (i, text) in lines.iter().enumerate() {
                let area = [x, top + i as f32 * line, w, line];
                self.place(area, side, label(text, small * self.u, c))
            }
            return;
        }
        // Smaller still is better than cut off. Only long names from elsewhere fade out.
        if let Some(size) = self.whole(text, size, w, LEAST) {
            return self.place(area, side, label(text, size * self.u, c));
        }
        let text = label(text, small * self.u, c)
            .max_w(w * self.u)
            .truncate_fade();
        self.place(area, side, text)
    }

    /// Text in up to `most` lines, whose first one is `area`. Returns the height it takes.
    pub fn lines(
        &mut self,
        [x, y, w, h]: [f32; 4],
        text: &str,
        size: f32,
        c: Color,
        most: usize,
    ) -> f32 {
        if self.width(text, size) <= w || most < 2 {
            self.fit([x, y, w, h], text, size, c);
            return h;
        }
        let size = size * 0.86;
        let line = size * 1.18;
        let lines = self.wrap(text, size, w, most);
        for (i, text) in lines.iter().enumerate() {
            self.fit([x, y + i as f32 * line, w, line], text, size, c)
        }
        (lines.len() as f32 * line).max(h)
    }

    /// Text on a colour of its own, which the text colour of the widget leaves alone.
    pub fn plain(&mut self, area: [f32; 4], words: &str, size: f32, c: Color, side: Side) {
        let font = studio::font(size * self.u, 600.);
        self.place(
            area,
            side,
            rune::text(words.to_string()).font(font).color(c),
        )
    }

    pub fn button(&self, [x, y, w, h]: [f32; 4], text: &str, fill: Color, c: Color) -> El {
        let size = 25. * ((w - 16.) / self.width(text, 25.)).clamp(0.6, 1.);
        let font = studio::font(size * self.u, 600.);
        self.area(x, y, w, h)
            .center()
            .radius(16. * self.u)
            .fill(fill)
            .child(rune::text(text.to_string()).font(font).color(c))
            .label(text.to_string())
    }

    pub fn symbol(&mut self, [x, y]: [f32; 2], size: f32, id: &str, c: Color) {
        let u = self.u;
        self.add(icons::symbol(id, size * u, c).absolute(x * u, y * u))
    }
}

pub fn width(text: &str, size: f32) -> f32 {
    rune_text::measure(text, &[], studio::font(size, 600.), None).0
}

/// Breaks a text between words where a line is full.
pub fn wrap(text: &str, size: f32, w: f32, most: usize) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for word in text.split_whitespace() {
        let full = lines.len() >= most;
        match lines.last_mut() {
            Some(line) if full || width(&format!("{line} {word}"), size) <= w => {
                line.push(' ');
                line.push_str(word)
            }
            _ => lines.push(word.into()),
        }
    }
    lines
}

/// The lines of a text, broken inside a word only where it is longer than a line.
pub fn wrap_all(text: &str, size: f32, w: f32) -> Vec<String> {
    let mut lines = Vec::new();
    for part in text.lines().filter(|part| !part.trim().is_empty()) {
        for line in wrap(part, size, w, usize::MAX) {
            let mut rest = line.as_str();
            while width(rest, size) > w {
                let ends: Vec<_> = rest.char_indices().map(|(i, _)| i).skip(1).collect();
                let fits = ends.partition_point(|&end| width(&rest[..end], size) <= w);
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

/// The size at which a text fits in so many lines. Some fonts are much wider than others.
pub fn fits(text: &str, size: f32, w: f32, lines: usize, u: f32) -> f32 {
    let whole = |size: f32| {
        // `Pen::lines` makes text that takes more than one line this much smaller.
        let small = size * 0.86 * u;
        let all = wrap(text, small, w * u, lines);
        all.iter().all(|line| width(line, small) <= w * u)
    };
    let sizes = [1., 0.92, 0.84, 0.76, 0.7].map(|part| size * part);
    sizes.into_iter().find(|s| whole(*s)).unwrap_or(sizes[4])
}

pub fn light() -> bool {
    themes::contrast(solid(ink(1.)), Color::srgb(0))
        < themes::contrast(solid(ink(1.)), Color::srgb(0xFFFFFF))
}

pub fn amber() -> Color {
    let amber = Color::srgb(if light() { 0x8A4B00 } else { 0xFFC24A });
    // On a red or yellow widget it would be lost.
    if themes::contrast(amber, solid(ink(0.17))) < 4. {
        ink(1.)
    } else {
        amber
    }
}

/// Black or white, whichever is easier to read on this colour.
pub fn readable(fill: Color) -> Color {
    let (dark, white) = (Color::srgb(0x14161C), Color::srgb(0xFFFFFF));
    if themes::contrast(fill, dark) >= themes::contrast(fill, white) {
        dark
    } else {
        white
    }
}

/// The text on a button in the accent.
pub fn over(fill: Color) -> Color {
    themes::on_accent(fill).unwrap_or_else(|| readable(fill))
}

/// The colour as it looks on the widget, for colours that let the background through.
pub fn solid(c: Color) -> Color {
    let ground = themes::ground().unwrap_or_else(|| oklcha(0.17, 0.005, 260., 1.));
    mix(ground, c.alpha(1.), c.a)
}

pub fn mix(a: Color, b: Color, t: f32) -> Color {
    Color {
        r: a.r + (b.r - a.r) * t,
        g: a.g + (b.g - a.g) * t,
        b: a.b + (b.b - a.b) * t,
        a: a.a + (b.a - a.a) * t,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn small_text_stays_inside_in_every_font() {
        let text = "This console has no gateway, so it does not know how fast the internet is.";
        let old = studio::TYPE.get();
        // Letters that change with their size, and some without a bold weight of their own.
        let names = [
            "",
            "Segoe UI Variable",
            "Segoe UI Symbol",
            "Arial Rounded MT",
        ];
        for name in names.map(studio::resolve) {
            if !name.is_empty() {
                studio::TYPE.set((rune::Family::intern(&name), false))
            }
            for u in [0.2, 0.25, 0.28, 0.35, 0.5, 1.] {
                let p = Pen::part(
                    &Pen {
                        u,
                        w: 1.,
                        h: 1.,
                        el: el(),
                    },
                    640.,
                    400.,
                );
                for line in p.wrap(text, 25.8, 560., 3) {
                    let drawn = width(&line, 25.8 * u);
                    assert!(drawn <= 560. * u + 0.01, "{line} at {u} in {name}");
                }
            }
        }
        studio::TYPE.set(old)
    }

    #[test]
    fn a_line_that_is_too_long_gets_smaller() {
        let text = "Then rain until after 16:25, heaviest at 16:20.";
        assert_eq!(fits(text, 30., 600., 2, 1.), 30.);
        let size = fits(text, 30., 280., 2, 1.);
        assert!(size < 30.);
        let lines = wrap(text, size * 0.86, 280., 2);
        assert!(lines.iter().all(|l| width(l, size * 0.86) <= 280.));
    }

    #[test]
    fn only_long_names_are_cut_off() {
        let pen = Pen {
            u: 1.,
            w: 1.,
            h: 1.,
            el: el(),
        };
        let text = "Another program listens";
        let wide = width(text, 30.);
        assert_eq!(pen.whole(text, 30., wide, LEAST), Some(30.));
        let size = pen.whole(text, 30., wide * 0.5, LEAST).unwrap();
        assert!(size > 13. && width(text, size) <= wide * 0.5, "{size}");
        assert_eq!(pen.whole(text, 30., wide * 0.4, LEAST), None);
    }

    #[test]
    fn nothing_of_a_text_is_lost() {
        let long = format!("Look at https://example.com/{} now\nBye", "a/".repeat(300));
        let lines = wrap_all(&long, 30., 500.);
        assert!(lines.len() > 3 && lines.iter().all(|l| width(l, 30.) <= 500.));
        let plain = |t: &str| t.split_whitespace().collect::<String>();
        assert_eq!(plain(&lines.concat()), plain(&long));
        assert_eq!(lines.last().unwrap(), "Bye");
    }
}
