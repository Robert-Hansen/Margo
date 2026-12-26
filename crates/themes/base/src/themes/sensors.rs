//! What a theme gets to draw, and the simplest way to draw it.
use super::*;

/// Draws a number that changes the way it was set for the widget: which widget and which
/// sensor in it, the digits, their font and their colour.
pub type Values<'a> = &'a dyn Fn(u64, usize, String, rune::TextStyle, Color) -> El;

pub struct Reading {
    pub id: u64,
    pub slot: usize,
    pub digits: String,
    pub unit: &'static str,
    pub name: String,
    /// The part of its range, or nothing for a sensor that shows as a number.
    pub part: Option<f32>,
    /// The colour of the threshold it crossed, for the graphic and for the number.
    pub graphic: Option<Color>,
    pub number: Option<Color>,
    pub guides: Vec<(f32, Color)>,
}

impl Reading {
    /// The number with its unit, never wider than `room`.
    pub fn number(&self, v: Values, size: f32, weight: f32, room: f32) -> El {
        let [number, unit, _] = studio::gauge_text();
        let font = |t: studio::GaugeText, size: f32| {
            if t.weight == 0 {
                studio::font(size, weight)
            } else {
                t.font(size)
            }
        };
        let (big, small) = (number.scaled(size), unit.scaled(size * 0.62));
        let sample = if self.digits.len() < 3 {
            "88"
        } else {
            self.digits.as_str()
        };
        let wide = rune_text::measure(sample, &[], font(number, big), None).0
            + rune_text::measure(self.unit, &[], font(unit, small), None).0
            + size * 0.05;
        let k = (room / wide.max(1.)).min(1.);
        let c = self.number.unwrap_or_else(|| studio::foreground(ink(0.99)));
        let mut line = row().center_y().gap(size * 0.05 * k).child(v(
            self.id,
            self.slot,
            self.digits.clone(),
            font(number, big * k),
            c,
        ));
        if !self.unit.is_empty() {
            line = line.child(
                text(self.unit)
                    .font(font(unit, small * k))
                    .color(c)
                    .offset(0., size * 0.09 * k),
            )
        }
        line
    }

    pub fn caption(&self, size: f32, room: f32) -> El {
        let [_, _, name] = studio::gauge_text();
        let size = size * self.squeeze(size, room);
        label(self.name.as_str(), size, ink(0.86))
            .font(name.font(name.scaled(size)))
            .max_w(room)
            .truncate_fade()
    }

    /// How much smaller the name must be to fit whole.
    pub fn squeeze(&self, size: f32, room: f32) -> f32 {
        let [_, _, name] = studio::gauge_text();
        let font = name.font(name.scaled(size));
        let wide = rune_text::measure(&self.name, &[], font, None).0;
        // A little air, because letters do not shrink evenly.
        (room / (wide * 1.02).max(1.)).clamp(0.4, 1.)
    }
}

/// The time and the date the way Preferences wants them.
pub struct Stamp {
    pub time: String,
    pub date: String,
    pub seconds: bool,
    /// The date in words, and not in numbers.
    pub words: bool,
}

impl Stamp {
    pub fn new(twelve: bool, seconds: bool, words: bool) -> Self {
        let now = clock();
        let time = now
            .format(match (twelve, seconds) {
                (false, false) => "%H:%M",
                (false, true) => "%H:%M:%S",
                (true, false) => "%-I:%M",
                (true, true) => "%-I:%M:%S",
            })
            .to_string();
        let mut date = now.written(if words {
            t!("dates-long")
        } else {
            t!("dates-numbers")
        });
        if twelve {
            date = format!("{}   {date}", now.format("%p"))
        }
        Self {
            time,
            date,
            seconds,
            words,
        }
    }
}

/// One size for the names of all readings, so that they look alike.
pub fn even(list: &[Reading], size: f32, room: f32) -> f32 {
    let least = list.iter().map(|r| r.squeeze(size, room));
    size * least.fold(1., f32::min)
}

/// Cells of about `ratio` times as wide as high, as large as they fit.
pub fn grid(
    list: &[Reading],
    w: f32,
    h: f32,
    ratio: f32,
    cell: impl Fn(usize, &Reading, f32, f32) -> El,
) -> El {
    let n = list.len().max(1);
    let size = |cols: usize| {
        let (cw, ch) = (w / cols as f32, h / n.div_ceil(cols) as f32);
        (cw / ratio).min(ch)
    };
    let cols = (1..=n)
        .rev()
        .max_by(|a, b| size(*a).total_cmp(&size(*b)))
        .unwrap_or(1);
    let (cw, ch) = (w / cols as f32, h / n.div_ceil(cols) as f32);
    let mut all = col().size(w, h);
    for (r, part) in list.chunks(cols).enumerate() {
        let mut line = row().size(w, ch);
        if ratio < 1.6 {
            // Round things stand in the middle of a row that is not full.
            line = line.justify_center()
        }
        for (c, reading) in part.iter().enumerate() {
            line = line.child(
                el().size(cw, ch)
                    .center()
                    .child(cell(r * cols + c, reading, cw, ch)),
            )
        }
        all = all.child(line)
    }
    all
}

pub fn own(r: &Reading, first: bool, c: Color) -> Color {
    r.graphic
        .or_else(|| studio::local_accent().filter(|_| first))
        .unwrap_or(c)
}

pub fn line_scale() -> f32 {
    [1., 0.6, 1.35, 1.75][studio::thickness()]
}

/// A needle is never quite still.
pub fn tremble(part: f32, t: f64, i: usize) -> f32 {
    let t = t * (1. + 0.13 * i as f64);
    (part + 0.005 * motion::wave(t, 1.9) + 0.003 * motion::wave(t, 0.73)).clamp(0., 1.)
}

/// A number over a thin bar.
pub fn meter(v: Values, i: usize, r: &Reading, w: f32, h: f32, c: Color) -> El {
    let room = w * 0.84;
    let size = (h * 0.34).min(room * 0.36);
    let bar = (size * 0.14 * line_scale()).max(1.);
    let mut words = col()
        .w(room)
        .gap(size * 0.06)
        .child(r.number(v, size, 560., room))
        .child(r.caption(size * 0.46, room));
    if let Some(part) = r.part {
        let mut track = el()
            .size(room, bar)
            .mt(size * 0.22)
            .radius(bar / 2.)
            .fill(ink(0.45))
            .child(
                el().absolute(0., 0.)
                    .size((room * part).max(bar), bar)
                    .radius(bar / 2.)
                    .fill(own(r, i == 0, c)),
            );
        for &(limit, c) in &r.guides {
            track = track.child(
                el().absolute(room * limit - bar * 0.3, -bar * 0.6)
                    .size(bar * 0.6, bar * 2.2)
                    .fill(c),
            )
        }
        words = words.child(track)
    }
    words
}
