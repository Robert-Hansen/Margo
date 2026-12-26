//! Glasses of water, soda or wine in four styles.
use super::fluid::{AT, Fluid, Pour};
use super::*;
use drinks::{SODA, WINE};
use shapes::{Point, Sketch, blend, darker, lighter, oval};
use std::f32::consts::PI;

// The styles, in the order of their names. The first has a glass for each.
const DROP: u8 = 1;
const TANK: u8 = 2;
const GLASS: u8 = 3;

/// The size of a glass and of the drop.
const VESSEL: Point = [240., 320.];
const MIDDLE: f32 = VESSEL[0] / 2.;
/// The rim of a glass.
const TOP: f32 = 18.;

struct Water<'a> {
    p: &'a Part<'a>,
    drink: u8,
    fluid: Fluid,
    glasses: u8,
    goal: u8,
    /// How many glasses the water shows now, on its way to `glasses`.
    level: f32,
    c: Color,
    inside: Color,
    wet: Color,
    shine: Color,
    rim: Color,
}

pub fn water(p: &Part) -> El {
    let glasses = p.state().glasses;
    let fluid = Fluid::new(p.s, p.id);
    let c = studio::local_accent().unwrap_or_else(|| drinks::color(p.s, p.mode));
    let w = Water {
        p,
        drink: drinks::drink(p.mode),
        glasses,
        goal: drinks::goals(p.mode)[p.n],
        level: fluid.level(glasses),
        fluid,
        c,
        inside: ink(0.24),
        wet: wet(c),
        shine: lighter(c, 0.35),
        rim: ink(0.8),
    };
    match p.face {
        DROP => w.beside(|u| w.drop(u), 158., 150.),
        TANK => w.tank(),
        // The bowl of a wine glass sits higher.
        GLASS if w.drink == WINE => w.beside(|u| w.glass(u, w.part(), false, true), 66., 118.),
        GLASS => w.beside(|u| w.glass(u, w.part(), false, true), 142., 116.),
        _ => w.each(),
    }
}

/// The colour of a drink: a deeper accent, on which the number can still be read.
fn wet(c: Color) -> Color {
    let words = ink(1.);
    let light = themes::contrast(words, Color::BLACK) < themes::contrast(words, Color::WHITE);
    let mixed = |i: usize| {
        let t = 0.06 * i as f32;
        if light {
            lighter(c, 0.1 + t)
        } else {
            darker(c, 0.25 + t)
        }
    };
    (0..10)
        .map(mixed)
        .find(|c| themes::contrast(*c, words) >= 4.5)
        .unwrap_or_else(|| mixed(10))
}

/// What stands below the number. Other drinks joke when the goal is reached.
fn note(drink: u8, glasses: u8, goal: u8) -> String {
    if glasses < goal {
        return t!("counters-of-glasses", goal = goal);
    }
    match (drink, glasses > goal) {
        (SODA, false) => t!("counters-soda-reached"),
        (SODA, true) => t!("counters-soda-more"),
        (WINE, false) => t!("counters-wine-reached"),
        (WINE, true) => t!("counters-wine-more"),
        _ => t!("counters-goal-reached"),
    }
    .to_owned()
}

fn add(s: &mut Session) {
    s.glasses = (s.glasses + 1).min(99)
}

/// Both sides of a body from `from` to `to`. More points lie at the ends, where it is round.
fn outline(walls: impl Fn(f32) -> Point, from: f32, to: f32) -> Vec<Point> {
    const STEPS: usize = 80;
    let at = |i: usize| {
        f32::midpoint(from, to) - (to - from) / 2. * (PI * i as f32 / STEPS as f32).cos()
    };
    let right = (0..=STEPS).map(|i| [walls(at(i))[1], at(i)]);
    let left = (0..=STEPS).rev().map(|i| [walls(at(i))[0], at(i)]);
    right.chain(left).collect()
}

impl Water<'_> {
    /// How full it is, from 0 to 1.
    fn part(&self) -> f32 {
        (self.level / self.goal as f32).min(1.)
    }

    /// The drink between two `walls`, with its surface at `y`.
    fn fill(
        &self,
        sketch: &mut Sketch,
        pour: &Pour,
        y: f32,
        walls: impl Fn(f32) -> Point,
        moved: bool,
    ) {
        if pour.floor - y < 0.5 && self.fluid.rests() {
            return;
        }
        let behind = blend(self.wet, self.shine, 0.45);
        let body = outline(&walls, y, pour.floor);
        let mut front = vec![];
        for (late, c) in [(0.15, behind), (0., self.wet)] {
            let size = if moved { 19. * pour.size } else { 0. };
            front = self.fluid.surface(walls(y), y, size, late);
            for p in &mut front {
                p[1] = p[1].clamp(pour.top, pour.floor)
            }
            let mut water = front.clone();
            water.extend(&body);
            sketch.fill(&water, c)
        }
        if moved {
            self.fluid.pour(sketch, pour, walls(y), y, self.shine)
        }
        if self.drink == SODA {
            self.fluid.fizz(sketch, pour, y, &walls, self.shine)
        }
        let full = y <= 0.5;
        if pour.floor - y > 0.5 && !full {
            // The round ends stay between the walls.
            let [from, to] = walls(y);
            if to - from > 6. {
                for p in &mut front {
                    p[0] = p[0].clamp(from + 2., to - 2.)
                }
                sketch.line(&front, 4. * pour.size.max(0.8), self.shine)
            }
        }
        if self.drink == SODA && moved {
            let foam = lighter(self.c, 0.78);
            self.fluid.foam(sketch, pour, &front, foam)
        }
    }

    /// The number, and below it what it counts to.
    fn words(&self, [size, below]: Point, width: f32) -> El {
        let Part { s, id, .. } = *self.p;
        let count = self.glasses.to_string();
        col()
            .center()
            .child(updates::value(s, id, 0, count, size, ink(1.)))
            .child(fitted(
                &note(self.drink, self.glasses, self.goal),
                below,
                width,
                ink(0.92),
            ))
    }

    fn pill(&self, key: &str, name: &str, w: f32, u: f32, update: fn(&mut Session)) -> El {
        let size = if name.chars().count() == 1 { 30. } else { 19. };
        let face = el()
            .size(w * u, 68. * u)
            .center()
            .radius(34. * u)
            .fill(ink(0.33))
            .child(fitted(name, size * u, (w - 16.) * u, ink(0.99)));
        self.p.touch(key, face, move |s, _| update(s))
    }

    fn less(&self, w: f32, u: f32) -> El {
        self.pill("less", "−", w, u, |s| {
            s.glasses = s.glasses.saturating_sub(1)
        })
    }

    fn clear(&self, w: f32, u: f32) -> El {
        self.pill("clear", t!("common-reset"), w, u, |s| s.glasses = 0)
    }

    fn more(&self, w: f32, u: f32) -> El {
        self.pill("more", "+", w, u, add)
    }

    /// A glass or a drop with its buttons at the side. A touch on it adds one too.
    fn beside(&self, sketch: impl Fn(f32) -> Sketch, top: f32, room: f32) -> El {
        const BUTTON: f32 = 84.;
        let Part {
            width,
            height,
            preview,
            ..
        } = *self.p;
        let [w, h] = VESSEL;
        if preview {
            let k = (height / h).min(width / w);
            return sketch(k).finish(w, h);
        }
        // The buttons stay large where the glass gets small.
        let u = (height / 228.).min(width / 320.).min(1.3);
        let side = (BUTTON + 14.) * u;
        let k = (height / h).min((width - side) / w);
        let words = self
            .words([82. * k, 20. * k], room * k)
            .absolute(0., top * k)
            .w(w * k);
        let vessel = el()
            .size(w * k, h * k)
            .radius(30. * k)
            .label(t!("counters-add-glass"))
            .child(sketch(k).finish(w, h).absolute(0., 0.))
            .child(words);
        let buttons = col()
            .gap(9. * u)
            .child(self.more(BUTTON, u))
            .child(self.clear(BUTTON, u))
            .child(self.less(BUTTON, u));
        row()
            .center()
            .gap(14. * u)
            .child(self.p.touch("glass", vessel, |s, _| add(s)))
            .child(buttons)
    }

    /// A glass that is `part` full. One of many is `small`: it has bolder lines and no marks.
    fn glass(&self, u: f32, part: f32, small: bool, moved: bool) -> Sketch {
        let (line, gap) = if small { (14., 14.) } else { (7., 9.) };
        let mut sketch = Sketch::new(u);
        let rim = if small && part <= 0. {
            ink(0.5)
        } else {
            self.rim
        };
        let wine = self.drink == WINE;
        let bottom = if wine { 232. } else { 314. };
        let half = |y: f32| {
            if !wine {
                return 104. - 26. * (y - TOP) / (bottom - TOP);
            }
            // The bowl is widest at its belly, and round below it.
            const BELLY: f32 = 128.;
            if y < BELLY {
                96. - 22. * ((BELLY - y) / (BELLY - TOP)).powi(2)
            } else {
                let down = (y - BELLY) / (bottom - BELLY);
                96. * (1. - down * down).max(0.).sqrt()
            }
        };
        let walls = |y: f32| [-1., 1.].map(|side| MIDDLE + side * half(y));
        let body = outline(walls, TOP, bottom);
        if wine {
            sketch.line(&[[MIDDLE, bottom], [MIDDLE, 302.]], line * 1.3, rim);
            sketch.fill(&oval([MIDDLE, 306.], [60., line * 0.9]), rim)
        }
        sketch.fill(&body, self.inside);
        // The water keeps the same distance to the glass on all sides.
        let floor = bottom - gap - if wine { 2. } else { 3. };
        let inner = |y: f32| {
            let w = if wine && y > 128. {
                let down = (y - 128.) / (floor - 128.);
                (96. - gap) * (1. - down * down).max(0.).sqrt()
            } else {
                half(y) - gap
            };
            [MIDDLE - w, MIDDLE + w]
        };
        let deep = if wine { 172. } else { 250. };
        let y = floor - part * deep;
        let straw = [[62., 3.], [91., floor - 4.]];
        let sipping = self.drink == SODA && (part > 0. || !small);
        let red = Color::srgb(0xE5484D);
        if sipping {
            sketch.line(&straw, line * 1.3, red)
        }
        let pour = Pour {
            top: 0.,
            floor,
            size: if small { 1.25 } else { 1. },
        };
        self.fill(&mut sketch, &pour, y, inner, moved);
        if sipping && part > 0. {
            // It shows through the drink.
            let across = (y + 8. - straw[0][1]) / (straw[1][1] - straw[0][1]);
            let from = straw[0][0] + (straw[1][0] - straw[0][0]) * across;
            sketch.line(&[[from, y + 8.], straw[1]], line, red.alpha(0.3))
        }
        if !small {
            for i in 1..=self.goal {
                let y = floor - deep * i as f32 / self.goal as f32;
                let long = if i % 2 == 0 { 17. } else { 10. };
                let right = inner(y)[1] - 3.;
                sketch.line(&[[right - long, y], [right, y]], 3., ink(0.95).alpha(0.5))
            }
        }
        // Both sides and the bottom, but not across the top.
        sketch.line(&body, line, rim);
        sketch
    }

    fn drop(&self, u: f32) -> Sketch {
        const TIP: f32 = 6.;
        const CENTRE: f32 = 200.;
        const R: f32 = 114.;
        const GAP: f32 = 11.;
        // Straight sides from the tip meet the circle where they touch it.
        let walls = |y: f32, gap: f32| {
            let r = R - gap;
            let top = CENTRE - (CENTRE - TIP) * r / R;
            let (sin, cos) = (r / (CENTRE - top)).asin().sin_cos();
            let join = CENTRE - r * sin;
            let half = if y >= join {
                (r * r - (y - CENTRE).powi(2)).max(0.).sqrt()
            } else {
                r * cos * (y - top).max(0.) / (join - top)
            };
            [MIDDLE - half, MIDDLE + half]
        };
        let mut sketch = Sketch::new(u);
        let body = outline(|y| walls(y, 0.), TIP, CENTRE + R);
        sketch.fill(&body, self.inside);
        let floor = CENTRE + R - GAP;
        let y = floor - self.part() * (2. * R + 10.);
        let half = walls(y, GAP)[1] - MIDDLE;
        // The stream begins where the drop is wide enough for it.
        let top = (0..80)
            .map(|i| TIP + i as f32 * 4.)
            .find(|&top| top >= y || walls(top, GAP)[1] - MIDDLE > half * AT + 9.);
        let pour = Pour {
            top: top.unwrap_or(y),
            floor,
            size: (half / 60.).clamp(0.35, 1.),
        };
        self.fill(&mut sketch, &pour, y, |y| walls(y, GAP), true);
        sketch.outline(&body, 7., self.c);
        sketch
    }

    /// The whole widget is the glass.
    fn tank(&self) -> El {
        const ROUND: f32 = 34.;
        const BUTTONS: f32 = 68. + 14.;
        let Part {
            width,
            height,
            preview,
            ..
        } = *self.p;
        let u = (width / 290.).min(height / 224.);
        let (w, h) = (width / u, height / u);
        let walls = |y: f32| {
            let e = ROUND - y.min(h - y).clamp(0., ROUND);
            let inset = ROUND - (ROUND * ROUND - e * e).max(0.).sqrt();
            [inset, w - inset]
        };
        let mut sketch = Sketch::new(u);
        // From the middle to both ends, as both are round.
        let mut body = outline(walls, h / 2., h);
        body.extend(outline(walls, h / 2., 0.).into_iter().rev());
        sketch.fill(&body, self.inside);
        let pour = Pour {
            top: 0.,
            floor: h,
            size: 1.2,
        };
        let y = h * (1. - self.part());
        self.fill(&mut sketch, &pour, y, walls, true);
        for i in 1..self.goal {
            let y = h * (1. - i as f32 / self.goal as f32);
            if y < h - ROUND {
                let long = if i % 2 == 0 { 26. } else { 18. };
                sketch.line(&[[w - long, y], [w - 8., y]], 3., ink(0.95).alpha(0.4))
            }
        }
        let drawing = sketch.finish(w, h);
        if preview {
            return drawing;
        }
        // The number grows with the room above the buttons.
        let size = ((h - BUTTONS) * 0.52).min(w * 0.4);
        let words = self
            .words([size * u, (13. + size * 0.09) * u], width - 80. * u)
            .absolute(0., 0.)
            .size(width, (h - BUTTONS) * u);
        let water = el()
            .size(width, height)
            .radius(ROUND * u)
            .label(t!("counters-add-glass"))
            .child(drawing.absolute(0., 0.))
            .child(words);
        let button = |el: El, x: f32| el.absolute(x * u, (h - BUTTONS) * u);
        el().size(width, height)
            .child(self.p.touch("glass", water, |s, _| add(s)))
            .child(button(self.less(86., u), 16.))
            .child(button(self.clear(106., u), w - 142.))
    }

    /// A glass for each. A touch fills all up to that one, or empties it again.
    fn each(&self) -> El {
        let Part {
            width,
            height,
            preview,
            ..
        } = *self.p;
        let rows = if self.goal > 4 { 2 } else { 1 };
        let columns = self.goal / rows;
        let u = (width / 360.).min(height / 230.);
        let gap = if preview { 1. } else { 6. * u };
        let head = if preview { 0. } else { 68. * u + gap };
        let w = (width - gap * (columns - 1) as f32) / columns as f32;
        let h = (height - head - gap * (rows - 1) as f32) / rows as f32;
        let mut all = col().center().gap(gap);
        if !preview {
            let room = width - 2. * (80. * u + gap);
            let words = self.words([42. * u, 18. * u], room).size(room, 68. * u);
            all = all.child(
                row()
                    .gap(gap)
                    .child(self.less(80., u))
                    .child(words)
                    .child(self.more(80., u)),
            )
        }
        for i in 0..rows {
            let mut line = row().gap(gap);
            for n in i * columns..(i + 1) * columns {
                line = line.child(self.one(n, w, h, u))
            }
            all = all.child(line)
        }
        all
    }

    fn one(&self, i: u8, w: f32, h: f32, u: f32) -> El {
        let k = (w / VESSEL[0]).min(h / VESSEL[1]);
        let part = (self.level - i as f32).clamp(0., 1.);
        // Only the glass that somebody fills or empties is moved.
        let moved = part > 0. && part < 1. || i + 1 == self.glasses;
        let sketch = self.glass(k, part, true, moved);
        let glass = el()
            .size(w, h)
            .center()
            .radius(14. * u)
            .child(sketch.finish(VESSEL[0], VESSEL[1]));
        if self.p.preview {
            return glass;
        }
        let glass = glass.label(t!("counters-glass", number = i + 1));
        self.p.touch(&format!("glass-{i}"), glass, move |s, _| {
            s.glasses = if s.glasses == i + 1 { i } else { i + 1 }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_drink_has_its_words_at_the_goal() {
        for drink in [drinks::WATER, SODA, WINE] {
            assert_eq!(note(drink, 3, 4), t!("counters-of-glasses", goal = 4));
        }
        assert_eq!(note(drinks::WATER, 9, 8), t!("counters-goal-reached"));
        assert_eq!(note(SODA, 4, 4), t!("counters-soda-reached"));
        assert_eq!(note(SODA, 5, 4), t!("counters-soda-more"));
        assert_eq!(note(WINE, 4, 4), t!("counters-wine-reached"));
        assert_eq!(note(WINE, 5, 4), t!("counters-wine-more"));
    }
}
