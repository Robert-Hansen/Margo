//! Draws in units of its own, so that the same picture fits every display.
use super::*;

/// The size of a picture in units: at least 640 by 360, and more to one side.
#[derive(Clone, Copy)]
pub struct Page {
    pub wide: f32,
    pub high: f32,
    size: [f32; 2],
    /// How many dots of the display one of these units has.
    pub unit: f32,
    /// Seconds that only the place of the time follows. In a picture that stands still it wanders
    /// too, by a step each minute.
    minute: f64,
}

impl Page {
    pub fn new(w: f32, h: f32) -> Self {
        let unit = (w / 640.).min(h / 360.);
        Self {
            wide: w / unit,
            high: h / unit,
            size: [w, h],
            unit,
            minute: (clock().timestamp() / 60) as f64 * 61.,
        }
    }

    fn pen(self, shape: Shape, wander: f64) -> Pen {
        Pen {
            shape,
            map: [self.unit, 0., 0., self.unit, 0., 0.],
            unit: self.unit,
            wander,
        }
    }

    /// Goes softly through `colors`, by a number from 0 to 1 that `part` has for each place. Large
    /// dark areas would show the steps between two colours as bands, so the dots are mixed.
    pub fn soft<const N: usize>(
        self,
        name: &'static str,
        colors: [(f32, u32); N],
        part: impl Fn(f32, f32) -> f32,
    ) -> El {
        let [w, h] = self.size;
        let half = self.wide.max(self.high) / 2.;
        // The same colours lie elsewhere on a display with another form.
        let form = (w / h * 1000.) as u32;
        let around = [w / 2., h / 2., half * self.unit];
        painted((name, form), around, 1., |[x, y], _| {
            let at = part(self.wide / 2. + x * half, self.high / 2. + y * half);
            let after = colors.iter().position(|c| c.0 > at).unwrap_or(N);
            let (from, to) = (colors[after.saturating_sub(1)], colors[after.min(N - 1)]);
            let mix = ((at - from.0) / (to.0 - from.0).max(1e-6)).clamp(0., 1.);
            let grain = motion::chance(x.to_bits() ^ y.to_bits().rotate_left(13)) - 0.5;
            let one = |shift: u32| {
                let of = |rgb: u32| (rgb >> shift & 255) as f32;
                (of(from.1) + (of(to.1) - of(from.1)) * mix + grain) / 255.
            };
            Dot([one(16), one(8), one(0), 1.])
        })
    }

    /// What never moves.
    pub fn still(self, draw: impl FnOnce(&mut Pen)) -> El {
        let mut pen = self.pen(Shape::new(), self.minute);
        draw(&mut pen);
        let [w, h] = self.size;
        layer(pen.shape, w, h)
    }

    /// What moves. At rest it shows the moment `pose`.
    pub fn moving(self, pose: f64, draw: impl Fn(&mut Pen, f64) + 'static) -> El {
        if !motion::on() {
            return self.still(|pen| draw(pen, pose));
        }
        let [w, h] = self.size;
        motion::layer(w, h, self.alive(draw))
    }

    /// The same for what moves less than a dot between two pictures.
    pub fn slowly(self, pose: f64, draw: impl Fn(&mut Pen, f64) + 'static) -> El {
        if !motion::on() {
            return self.still(|pen| draw(pen, pose));
        }
        let [w, h] = self.size;
        motion::slow_layer(w, h, self.alive(draw))
    }

    fn alive(self, draw: impl Fn(&mut Pen, f64) + 'static) -> impl Fn(f64, Shape) -> Shape {
        move |t, shape| {
            let mut pen = self.pen(shape, t);
            draw(&mut pen, t);
            pen.shape
        }
    }

    /// From side to side, `high` down from `y`.
    pub fn band(self, y: f32, high: f32) -> Vec<[f32; 2]> {
        quad(0., y, self.wide, high)
    }
}

pub struct Pen {
    shape: Shape,
    /// From where it draws to the display, as in `Area::transformed`.
    map: [f32; 6],
    unit: f32,
    wander: f64,
}

impl Pen {
    /// Draws around another place, turned and stretched.
    pub fn at(
        &mut self,
        place: [f32; 2],
        turn: f32,
        [sx, sy]: [f32; 2],
        draw: impl FnOnce(&mut Self),
    ) {
        let old = self.map;
        let [a, b, c, d, _, _] = old;
        let (sin, cos) = turn.sin_cos();
        let [tx, ty] = self.to(place);
        self.map = [
            (a * cos + c * sin) * sx,
            (b * cos + d * sin) * sx,
            (c * cos - a * sin) * sy,
            (d * cos - b * sin) * sy,
            tx,
            ty,
        ];
        draw(self);
        self.map = old
    }

    fn to(&self, [x, y]: [f32; 2]) -> [f32; 2] {
        let [a, b, c, d, tx, ty] = self.map;
        [a * x + c * y + tx, b * x + d * y + ty]
    }

    fn all(&self, points: impl AsRef<[[f32; 2]]>) -> Vec<[f32; 2]> {
        points.as_ref().iter().map(|p| self.to(*p)).collect()
    }

    fn add(&mut self, draw: impl FnOnce(Shape) -> Shape) {
        self.shape = draw(std::mem::take(&mut self.shape))
    }

    pub fn fill(&mut self, points: impl AsRef<[[f32; 2]]>, c: Color) {
        let points = self.all(points);
        self.add(|s| s.fill(points, c))
    }

    /// Light around a place, `bright` from the middle, where the part is 0, to the edge at 1. In a
    /// square it is worked out for each dot, so no rings show in the dark.
    pub fn glow(&mut self, x: f32, y: f32, r: f32, c: Color, bright: impl Fn(f32) -> f32) {
        let ([x, y], r) = (self.to([x, y]), r * self.unit);
        let light = Gradient::radial([x, y], [r, r], fading::<8>(c, bright));
        self.add(|s| s.rect_gradient([x - r, y - r, 2. * r, 2. * r], light))
    }

    /// Light that fades from `a` to `b`.
    pub fn beam(
        &mut self,
        points: impl AsRef<[[f32; 2]]>,
        [a, b]: [[f32; 2]; 2],
        c: Color,
        bright: impl Fn(f32) -> f32,
    ) {
        let light = Gradient::linear(self.to(a), self.to(b), fading::<32>(c, bright));
        let points = self.all(points);
        self.add(|s| s.fill_gradient(points, light))
    }

    /// Shapes that stay the same are cut into triangles once, and then only moved.
    pub fn area(&mut self, area: &Area, c: Color) {
        let area = area.transformed(self.map);
        self.add(|s| s.fill_area(&area, c))
    }

    pub fn shade_area(&mut self, area: &Area, gradient: &Gradient) {
        let (area, gradient) = (area.transformed(self.map), gradient.transformed(self.map));
        self.add(|s| s.fill_area_gradient(&area, gradient))
    }

    pub fn line(&mut self, points: impl AsRef<[[f32; 2]]>, bold: f32, c: Color) {
        let (points, bold) = (self.all(points), bold * self.unit);
        self.add(|s| s.stroke_with(points, false, bold, LineCap::Round, c))
    }

    /// A line between two points, which costs less.
    pub fn dash(&mut self, a: [f32; 2], b: [f32; 2], bold: f32, c: Color) {
        let (a, b, bold) = (self.to(a), self.to(b), bold * self.unit);
        self.add(|s| s.segment(a, b, bold, LineCap::Round, c))
    }

    pub fn ring(&mut self, x: f32, y: f32, r: f32, bold: f32, c: Color) {
        let (points, bold) = (self.all(disc(x, y, r)), bold * self.unit);
        self.add(|s| s.stroke_with(points, true, bold, LineCap::Butt, c))
    }

    pub fn dot(&mut self, x: f32, y: f32, r: f32, c: Color) {
        let ([x, y], r) = (self.to([x, y]), r * self.unit);
        self.add(|s| dot(s, x, y, r, c))
    }

    /// How far the time is from its usual place. It goes `far` to each side, and is back after
    /// `seconds`.
    pub fn drift(&self, far: f32, seconds: f64) -> f32 {
        far * motion::wave(self.wander, seconds)
    }
}

/// A colour that gets weaker. Shapes have few steps between two colours, so there are many colours.
fn fading<const N: usize>(c: Color, bright: impl Fn(f32) -> f32) -> [(f32, Color); N] {
    std::array::from_fn(|i| {
        let part = i as f32 / (N - 1) as f32;
        (part, c.alpha(bright(part)))
    })
}

/// Goes from 0 to 1 while `x` does, slowly at both ends.
pub fn ease(x: f32) -> f32 {
    let x = x.clamp(0., 1.);
    x * x * (3. - 2. * x)
}

/// The sine of `speed * t + start`, which is still exact after days.
pub fn spin(t: f64, speed: f64, start: f32) -> f32 {
    ((t * speed) % std::f64::consts::TAU + f64::from(start)).sin() as f32
}

/// A shape in the words that SVG has for paths.
pub fn cut(path: &str) -> Area {
    Area::new(&Path::from_svg(path), FillRule::NonZero)
}
