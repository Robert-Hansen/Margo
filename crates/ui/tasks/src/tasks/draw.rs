//! What the task widgets are drawn with.
pub use margo_ui_kit::pen::*;

use super::*;
use rune::{LineCap, Shape, canvas};

/// What only apps need of the pen.
pub trait Apps {
    /// The state has a shape as well, so it does not depend on its colour.
    fn mark(&mut self, at: [f32; 2], size: f32, state: State);

    fn icon(&mut self, at: [f32; 2], d: f32, app: &App);
}

impl Apps for Pen {
    fn mark(&mut self, [x, y]: [f32; 2], size: f32, state: State) {
        let u = self.u;
        self.add(mark(size * u, state).absolute(x * u, y * u))
    }

    fn icon(&mut self, [x, y]: [f32; 2], d: f32, app: &App) {
        let base = self.area(x, y, d, d);
        let pixels = app
            .icon
            .clone()
            .or_else(|| app.picture.as_deref().and_then(picture));
        let icon = if let Some(pixels) = pixels {
            base.pixels_fit(&pixels, rune::SurfaceFit::Fit)
        } else {
            let fill = Color::srgb(COLORS[app.color]);
            let letter: String = app
                .name
                .chars()
                .take(1)
                .flat_map(char::to_uppercase)
                .collect();
            let font = studio::font(d * 0.56 * self.u, 700.);
            base.center()
                .radius(d * 0.26 * self.u)
                .fill(fill)
                .child(rune::text(letter).font(font).color(readable(fill)))
        };
        self.add(icon)
    }
}

/// A picture in a file, once it is read.
fn picture(path: &std::path::Path) -> Option<rune::Pixels> {
    thread_local! {
        static CACHE: rune::ImageCache = rune::ImageCache::new(Arc::new(|| {}));
        static HELD: std::cell::RefCell<HashMap<std::path::PathBuf, rune::Image>> = Default::default();
    }
    HELD.with_borrow_mut(|held| {
        if held.len() > 100 {
            held.clear()
        }
        let image = held
            .entry(path.to_owned())
            .or_insert_with(|| CACHE.with(|c| c.file(path, 128., 1.)));
        image.size().map(|_| image.pixels().clone())
    })
}

fn mark(d: f32, state: State) -> El {
    let round = |r: f32| -> Vec<[f32; 2]> {
        (0..36)
            .map(|i| {
                let a = i as f32 / 36. * std::f32::consts::TAU;
                [d / 2. + r * a.cos(), d / 2. + r * a.sin()]
            })
            .collect()
    };
    let at = |points: &[[f32; 2]]| points.iter().map(|p| p.map(|v| v * d)).collect::<Vec<_>>();
    let shape = Shape::new();
    canvas(match state {
        State::Running => shape.fill(round(d * 0.36), running()),
        State::Background => {
            shape.stroke_with(round(d * 0.32), true, d * 0.14, LineCap::Round, ink(0.8))
        }
        State::Minimized => shape.stroke_with(
            at(&[[0.18, 0.66], [0.82, 0.66]]),
            false,
            d * 0.17,
            LineCap::Round,
            ink(0.8),
        ),
        State::Hung => {
            let c = amber();
            let dark = readable(c);
            shape
                .fill(at(&[[0.5, 0.06], [0.97, 0.92], [0.03, 0.92]]), c)
                .stroke_with(
                    at(&[[0.5, 0.38], [0.5, 0.6]]),
                    false,
                    d * 0.1,
                    LineCap::Round,
                    dark,
                )
                .stroke_with(
                    at(&[[0.5, 0.77], [0.5, 0.775]]),
                    false,
                    d * 0.11,
                    LineCap::Round,
                    dark,
                )
        }
    })
    .size(d, d)
}

/// Points down at the column that the list follows.
pub fn arrow(d: f32, c: Color) -> El {
    let points = vec![[0., d * 0.25], [d, d * 0.25], [d / 2., d * 0.85]];
    canvas(Shape::new().fill(points, c)).size(d, d)
}

pub fn warm(_: &Deck) -> Color {
    studio::local_accent()
        .or_else(themes::accent)
        .unwrap_or_else(brand)
}

/// For a second line next to one in the accent.
pub fn second(s: &Deck) -> Color {
    let base = if light() { 0x1F6FA8 } else { 0x56B4E9 };
    let [_, a, b, _] = warm(s).to_oklab();
    // Next to a blue accent it is yellow instead.
    if b < -0.05 && a < 0.06 {
        Color::srgb(if light() { 0x8A5A00 } else { 0xF2C14E })
    } else {
        Color::srgb(base)
    }
}

fn running() -> Color {
    Color::srgb(if light() { 0x1F6FA8 } else { 0x7FD1FF })
}

/// From quiet at 0 to the accent at 1, as far as the text on it stays easy to read.
pub fn heat(s: &Deck, v: f32) -> Color {
    let (quiet, warm, text) = (solid(ink(0.23)), warm(s), solid(ink(1.)));
    let mut most: f32 = 1.;
    while most > 0.05 && themes::contrast(mix(quiet, warm, most), text) < 4.6 {
        most -= 0.05
    }
    let v = v.clamp(0., 1.);
    if v < 0.01 {
        return ink(0.23);
    }
    mix(quiet, warm, most * v.powf(0.7))
}
