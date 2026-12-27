//! The day by hour, as blocks in the colours of the programs.
use super::*;

const HOUR: u32 = 60;
/// Fewer hours would make a short morning look like a whole day.
const LEAST: u32 = 8 * HOUR;
const TOP: f32 = LEVEL;
const TIMES: f32 = 42.;
const FOOT: f32 = 52.;
/// The least and the most height of the blocks.
const LOW: f32 = 56.;
const TALL: f32 = 420.;
/// The least width of a block.
const THIN: f32 = 8.;

/// The hours around everything that was counted, and around now.
pub fn hours(ends: Option<[u32; 2]>, now: Option<u32>) -> [u32; 2] {
    let whole = MINUTES as u32;
    let first = ends.map(|e| e[0]).into_iter().chain(now).min();
    let last = ends.map(|e| e[1]).into_iter().chain(now).max();
    let from = first.unwrap_or(9 * HOUR) / HOUR * HOUR;
    // The line for now does not stand at the very end.
    let to = last.map_or(from, |last| (last / HOUR + 1) * HOUR);
    let to = to.max(from + LEAST).min(whole);
    [from.min(to - LEAST), to]
}

impl View<'_> {
    /// The day with its title and a sentence, or without the title where it stands above.
    pub fn chart(&self, p: &mut Pen, titled: bool) {
        let chosen = self.chosen();
        let (mut top, mut foot) = (if titled { TOP } else { 0. }, FOOT);
        // With little room the sentence goes first, then the title.
        if p.h - top - foot - TIMES < LOW {
            foot = 0.
        }
        if p.h - top - TIMES < LOW {
            top = 0.
        }
        if top > 0. {
            self.head(p, chosen)
        }
        let room = p.h - top - foot - TIMES;
        let high = room.min(TALL);
        let y = top + (room - high) / 2.;
        self.blocks(p, [y, high], chosen);
        if foot > 0. {
            let text = chosen.map_or_else(|| self.longest(), |c| self.before(&c.name));
            entire(p, [4., p.h - 50., p.w - 8., 50.], &text, 31., ink(1.))
        }
    }

    /// What the blocks show, and the way to the days before.
    fn head(&self, p: &mut Pen, chosen: Option<&Program>) {
        let (back, first) = (self.open.back, self.time.first());
        let title = chosen.map_or(t!("day-in-front"), |c| &c.name);
        let date = self.date(back, t!("dates-short"));
        let wide = pen::width(&date, 28.) + 12.;
        if first == 0 && back == 0 {
            let wide = if p.w > 640. { wide } else { 0. };
            p.right([p.w - wide - 4., 0., wide, 56.], &date, 28., dim());
            return p.fit([4., 0., p.w - wide - 24., 56.], title, 36., ink(1.));
        }
        const KEY: f32 = 80.;
        let dated = p.w > 700.;
        let middle = if dated { wide + 20. } else { 12. };
        let left = p.w - KEY * 2. - middle;
        if dated {
            p.middle([left + KEY, 0., middle, 76.], &date, 28., dim())
        }
        let program = self.open.program.clone();
        let to = |back| {
            let program = program.clone();
            self.show(Open { back, program })
        };
        let mut button = |x, glyph, name, key, back: Option<u32>| {
            let area = [x, 0., KEY, 76.];
            let b = Button {
                glyph,
                name,
                fill: ink(0.32),
                key,
            };
            // At an end the arrow stays in its place, but does nothing.
            if let Some(back) = back {
                self.sheet.button(p, area, &b, to(back))
            } else {
                let face = sheet::face(p, area, &b).opacity(0.35);
                p.add(face)
            }
        };
        let before = (back < first).then_some(back + 1);
        button(left, "left", t!("common-previous"), "day-previous", before);
        let after = back.checked_sub(1);
        let x = left + KEY + middle;
        button(x, "right", t!("common-next"), "day-next", after);
        p.fit([4., 0., left - 20., 76.], title, 36., ink(1.))
    }

    fn blocks(&self, p: &mut Pen, [y, high]: [f32; 2], chosen: Option<&Program>) {
        let day = self.day();
        let now = (self.open.back == 0).then(|| minute(self.time.now()));
        let [from, to] = hours(day.and_then(Day::ends), now);
        let each = p.w / (to - from) as f32;
        let place = |minute: u32| (minute - from) as f32 * each;
        times(p, [y, high], [from, to], each);
        let label = t!("day-graph", from = clock(from), to = clock(to));
        let picture = p.area(0., y, p.w, high).label(label);
        p.add(picture);
        let steps = [1, 2, 3, 5, 10, 15, 20, 30];
        let step = steps.into_iter().find(|step| *step as f32 * each >= THIN);
        let only = chosen.map(|c| c.name.as_str());
        let blocks = day.map(|day| (day, day.blocks([from, to], step.unwrap_or(HOUR), only)));
        for (day, block) in blocks
            .iter()
            .flat_map(|(day, all)| all.iter().map(|b| (*day, b)))
        {
            let program = day.program(block.program);
            let color = paint(program);
            let lit = only.is_none_or(|name| name == program.name);
            let color = if lit { color } else { color.alpha(0.22) };
            // A wide step reaches beyond now.
            let until = now.map_or(block.to, |now| block.to.min(now + 1));
            let (x, end) = (place(block.from), place(until));
            let area = [x + 1.5, y + 14., (end - x - 3.).max(2.), high - 28.];
            p.fill(area, 14., color)
        }
        if let Some(now) = now {
            p.fill([place(now) - 2., y, 4., high], 2., ink(1.))
        }
    }
}

/// Thin lines for the hours with their names below, as many as there is room for.
fn times(p: &mut Pen, [y, high]: [f32; 2], [from, to]: [u32; 2], each: f32) {
    let size = 27.;
    let room = pen::width("00:00", size) + 24.;
    let steps = [1, 2, 3, 4, 6, 12].map(|hours| hours * HOUR);
    let step = steps.into_iter().find(|s| *s as f32 * each >= room);
    for at in (from..to).step_by(step.unwrap_or(LEAST) as usize) {
        let x = (at - from) as f32 * each;
        p.fill([x, y, 2., high], 1., ink(1.).alpha(0.16));
        // The first one begins at the edge, and none ends beyond the other.
        if x + room - 20. <= p.w {
            p.text([x, y + high + 6., room, 36.], &clock(at), size, dim())
        }
    }
}

fn clock(minute: u32) -> String {
    format!("{:02}:{:02}", minute / 60 % 24, minute % 60)
}
