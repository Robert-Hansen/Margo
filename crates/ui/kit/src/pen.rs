//! Draws widgets in pixels of the display, with text that fits and colours that can be read.
use super::*;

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

    /// A part of it with a place of its own.
    pub fn part(whole: &Pen, w: f32, h: f32) -> Self {
        let u = whole.u;
        Self {
            u,
            w,
            h,
            el: el().size(w * u, h * u),
        }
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

    pub fn sized(&mut self, area: [f32; 4], text: &str, size: f32, c: Color, side: Side) {
        let [x, y, w, h] = area;
        if w <= 1. || text.is_empty() {
            return;
        }
        let small = size * 0.78;
        let wide = width(text, size);
        if wide <= w {
            return self.place(area, side, label(text, size * self.u, c));
        }
        if wide * 0.78 <= w {
            // A little less, because letters do not shrink evenly.
            let size = size * (w / wide) * 0.985;
            return self.place(area, side, label(text, size * self.u, c));
        }
        // Then it takes two lines, where there is room for them.
        let lines = if h >= small * 2.2 {
            wrap(text, small, w, 2)
        } else {
            Vec::new()
        };
        if lines.len() == 2 && lines.iter().all(|l| width(l, small) <= w) {
            let line = small * 1.15;
            let top = y + (h - line * 2.) / 2.;
            for (i, text) in lines.iter().enumerate() {
                let area = [x, top + i as f32 * line, w, line];
                self.place(area, side, label(text, small * self.u, c))
            }
            return;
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
        if width(text, size) <= w || most < 2 {
            self.fit([x, y, w, h], text, size, c);
            return h;
        }
        let size = size * 0.86;
        let line = size * 1.18;
        let lines = wrap(text, size, w, most);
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
        let size = 25. * ((w - 16.) / width(text, 25.)).clamp(0.6, 1.);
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
