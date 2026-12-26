//! Drawing of things that look solid: dice, coins and glasses.
use super::*;
use rune::{LineCap, Shape};
use std::f32::consts::TAU;

pub type Point = [f32; 2];

/// Between two colours, as the eye sees them.
pub fn blend(a: Color, b: Color, t: f32) -> Color {
    let (a, b) = (a.to_oklab(), b.to_oklab());
    Color::from_oklab_mapped(std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t))
}

pub fn darker(c: Color, t: f32) -> Color {
    blend(c, Color::BLACK, t)
}

pub fn lighter(c: Color, t: f32) -> Color {
    blend(c, Color::WHITE, t)
}

/// What can be read best on a surface: nearly black or white.
pub fn pen(on: Color) -> Color {
    let dark = darker(on, 0.86);
    if themes::contrast(on, dark) >= themes::contrast(on, Color::WHITE) {
        dark
    } else {
        Color::WHITE
    }
}

pub fn oval([x, y]: Point, [rx, ry]: Point) -> Vec<Point> {
    const POINTS: usize = 64;
    (0..POINTS)
        .map(|i| {
            let a = TAU * i as f32 / POINTS as f32;
            [x + rx * a.cos(), y + ry * a.sin()]
        })
        .collect()
}

/// A drawing in units of its own, which `u` turns into pixels.
pub struct Sketch {
    shape: Shape,
    u: f32,
}

impl Sketch {
    pub fn new(u: f32) -> Self {
        Self {
            shape: Shape::new(),
            u,
        }
    }

    fn add(&mut self, draw: impl FnOnce(Shape) -> Shape) {
        self.shape = draw(std::mem::take(&mut self.shape));
    }

    fn scaled(&self, points: &[Point]) -> Vec<Point> {
        points.iter().map(|p| p.map(|v| v * self.u)).collect()
    }

    pub fn fill(&mut self, points: &[Point], c: Color) {
        let points = self.scaled(points);
        self.add(|s| s.fill(points, c))
    }

    pub fn line(&mut self, points: &[Point], width: f32, c: Color) {
        let (points, width) = (self.scaled(points), width * self.u);
        self.add(|s| s.stroke_with(points, false, width, LineCap::Round, c))
    }

    pub fn outline(&mut self, points: &[Point], width: f32, c: Color) {
        let (points, width) = (self.scaled(points), width * self.u);
        self.add(|s| s.stroke_with(points, true, width, LineCap::Round, c))
    }

    /// Filled, and `round` larger on every side, which makes the corners round.
    pub fn soft(&mut self, points: &[Point], round: f32, c: Color) {
        self.fill(points, c);
        self.outline(points, round * 2., c)
    }

    pub fn finish(self, w: f32, h: f32) -> El {
        rune::canvas(self.shape).size(w * self.u, h * self.u)
    }
}
