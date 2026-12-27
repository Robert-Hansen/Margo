//! The shapes of what is still loading, so that a widget is never empty meanwhile.
use super::*;
use pen::Pen;

/// How the lines of a list are, for the shapes in their place.
pub struct Rows {
    pub high: f32,
    pub gap: f32,
    /// The least width of a line.
    pub column: f32,
    /// Whether a face stands in front, and not a tile.
    pub round: bool,
}

impl Pen {
    /// Draws shapes that wait. A light passes over them where `moves` says so and the person
    /// did not turn that off.
    pub fn waiting(&mut self, moves: bool, draw: impl FnOnce(&mut Self)) {
        let all = self.area(0., 0., self.w, self.h);
        self.add(all.label(t!("common-loading")));
        if moves {
            draw(self)
        } else {
            themes::at_rest(|| draw(self))
        }
    }

    /// One shape. The light goes over all of them together, from the top left on.
    pub fn bone(&mut self, [x, y, w, h]: [f32; 4], radius: f32) {
        if w < 1. || h < 1. {
            return;
        }
        let u = self.u;
        let bone = flair::bone_with(w * u, h * u, radius * u, (x + y) / 300.);
        self.add(el().absolute(x * u, y * u).child(bone))
    }

    /// In the place of text of this size, in the middle of its line.
    pub fn bar(&mut self, [x, y, w, h]: [f32; 4], size: f32) {
        let high = (size * 0.7).min(h);
        self.bone([x, y + (h - high) / 2., w, high], high / 2.)
    }

    /// An icon and two lines of text, in the place of something with a name.
    pub fn entry(&mut self, [x, y, w, h]: [f32; 4], d: f32, round: bool, name: f32) {
        let radius = if round { d / 2. } else { d * 0.28 };
        self.bone([x, y + (h - d) / 2., d, d], radius);
        let (left, room) = (x + d + 22., w - d - 26.);
        let middle = y + h / 2.;
        self.bar([left, middle - 39., room * name, 42.], 31.);
        self.bar([left, middle + 2., room * name * 0.7, 34.], 26.)
    }

    /// As many lines as fit from `top` on.
    pub fn rows(&mut self, top: f32, like: &Rows) {
        let room = self.h - top;
        if room < TOO_LOW {
            return;
        }
        let across = ((self.w + like.gap) / (like.column + like.gap)).floor();
        let across = across.max(1.);
        let down = ((room + like.gap) / (like.high + like.gap)).floor().max(1.);
        let w = (self.w + like.gap) / across - like.gap;
        let h = ((room + like.gap) / down - like.gap).min(like.high * 1.2);
        for i in 0..(across * down) as usize {
            let (column, line) = (i % across as usize, i / across as usize);
            let x = column as f32 * (w + like.gap);
            let y = top + line as f32 * (h + like.gap);
            // Names are not all as long.
            let name = [0.62, 0.48, 0.7, 0.55][(line + column) % 4];
            self.entry([x + 2., y, w - 2., h], (h - 18.).min(78.), like.round, name)
        }
    }
}

/// Below this height not even one line fits.
const TOO_LOW: f32 = 60.;
