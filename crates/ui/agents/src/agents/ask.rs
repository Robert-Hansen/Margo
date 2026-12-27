//! What an agent wants to do, all of it, and the two answers. Nobody should allow what they
//! cannot read.
use super::*;

/// More lines than this are answered in the terminal.
const MOST: usize = 300;
const SIZE: f32 = 29.;
const HIGH: f32 = 40.;

pub fn question(act: Act) -> &'static str {
    match act {
        Act::Run => t!("agents-ask-run"),
        Act::Read => t!("agents-ask-read"),
        Act::Write => t!("agents-ask-write"),
        Act::Search => t!("agents-ask-search"),
        Act::Web => t!("agents-ask-web"),
        Act::Other => t!("agents-ask-other"),
    }
}

/// Letters that nobody sees, that turn others around or that look like a space.
fn hides(c: char) -> bool {
    c.is_control()
        || c.is_whitespace() && c != ' '
        || matches!(c, '\u{ad}' | '\u{34f}' | '\u{600}'..='\u{605}' | '\u{61c}' | '\u{6dd}'
            | '\u{70f}' | '\u{890}'..='\u{891}' | '\u{8e2}' | '\u{115f}'..='\u{1160}'
            | '\u{17b4}'..='\u{17b5}' | '\u{180b}'..='\u{180f}' | '\u{200b}'..='\u{200f}'
            | '\u{2028}'..='\u{202e}' | '\u{2060}'..='\u{206f}' | '\u{2800}' | '\u{3164}'
            | '\u{fe00}'..='\u{fe0f}' | '\u{feff}' | '\u{ffa0}' | '\u{fff0}'..='\u{fffb}'
            | '\u{110bd}' | '\u{110cd}' | '\u{13430}'..='\u{1345f}'
            | '\u{1bca0}'..='\u{1bca3}' | '\u{1d173}'..='\u{1d17a}'
            | '\u{e0000}'..='\u{e0fff}')
}

/// Writes such letters as numbers. Otherwise a command could look like another one.
fn visible(text: &str) -> String {
    let mut all = String::new();
    for c in text.chars() {
        match c {
            '\n' => all.push(c),
            '\t' => all.push_str("    "),
            c if hides(c) => all.extend(c.escape_unicode()),
            c => all.push(c),
        }
    }
    all
}

/// The lines of a text that is `w` wide, broken anywhere if need be, so that nothing is lost.
pub fn pieces(text: &str, size: f32, w: f32) -> Vec<String> {
    let mut lines = Vec::new();
    for line in visible(&text.replace("\r\n", "\n")).split('\n') {
        let mut rest = line;
        loop {
            if lines.len() > MOST {
                return lines;
            }
            if pen::width(rest, size) <= w {
                lines.push(rest.to_owned());
                break;
            }
            let ends: Vec<_> = rest.char_indices().map(|(i, _)| i).skip(1).collect();
            let fits = ends.partition_point(|&end| pen::width(&rest[..end], size) <= w);
            let end = ends[fits.max(1) - 1];
            // Better after a word, unless that word is as long as the line.
            let end = match rest[..end].rfind(' ') {
                Some(space) if !rest[..space].trim().is_empty() => space + 1,
                _ => end,
            };
            lines.push(rest[..end].to_owned());
            rest = &rest[end..]
        }
    }
    lines
}

impl View<'_> {
    pub fn ask(&self, p: &mut Pen, top: f32, ask: &Ask) {
        // A small widget has smaller buttons, but never smaller than a finger needs.
        let high = (p.h * 0.2).clamp(sheet::TOUCH / 0.85, 108.);
        let bottom = p.h - high;
        let inner = p.w - 48.;
        let lines = pieces(&ask.what, SIZE * p.u, inner * p.u);
        let long = lines.len() > MOST;
        let folder = ask.folder.trim_end_matches(['/', '\\']);
        let folder = folder.rsplit(['/', '\\']).next().unwrap_or_default();
        let foot = if folder.is_empty() || bottom - top < 170. {
            0.
        } else {
            44.
        };
        let area = [0., top, p.w, bottom - top - foot - 14.];
        let area_high = area[3];
        p.fill(area, 24., ink(1.).alpha(0.09));
        let mut inside = Pen::part(p, p.w, area[3]);
        let (id, widget) = (ask.id, self.sheet.id);
        let whole = lines.len() as f32 * HIGH + 28.;
        let read = whole <= area[3] || self.a.read(widget, id);
        if long {
            let area = [24., 0., inner, area[3]];
            inside.fit(area, t!("agents-long"), 30., ink(1.))
        } else {
            let line = |(i, text): (usize, &String)| {
                let y = (14. + i as f32 * HIGH) * p.u;
                rune::text(text.clone())
                    .font(studio::font(SIZE * p.u, 600.))
                    .color(ink(1.))
                    .absolute(24. * p.u, y)
            };
            let parts = lines.iter().enumerate().map(line).collect();
            let name = format!("ask-{}", ask.id);
            // Who came to the end saw all of it.
            let end = |place: El| {
                place.on_scroll_tail_gap_if(HIGH / 2. * p.u, move |s: &mut Deck, far| {
                    let mut a = s.agents.lock().unwrap();
                    let new = !far && !a.read(widget, id);
                    if new {
                        a.show(widget, Some((id, true)))
                    }
                    new
                })
            };
            self.sheet
                .scroll_with(&mut inside, [0., whole], &name, parts, end)
        }
        p.add(inside.done().absolute(0., top * p.u));
        if foot > 0. {
            let text = t!("agents-folder", name = folder);
            p.fit([4., bottom - foot - 14., p.w - 8., foot], &text, 26., dim())
        }
        if !self.sheet.acts() {
            return;
        }
        if long {
            let b = Button {
                glyph: "keyboard",
                name: t!("agents-to-terminal"),
                fill: blue(),
                key: "agents-leave",
            };
            let area = [0., bottom, p.w, high];
            let leave = move |s: &mut Deck| s.agents.lock().unwrap().leave(id);
            return self.sheet.button(p, area, &b, leave);
        }
        self.asked.set(Some((id, read)));
        // The card can also pass it on. The widget is left alone for that.
        let count = if widget == CARD { 3. } else { 2. };
        let w = (p.w - 16. * (count - 1.)) / count;
        if widget == CARD {
            let b = Button {
                glyph: "",
                name: t!("agents-to-terminal"),
                fill: ink(0.32),
                key: "agents-leave",
            };
            let area = [2. * (w + 16.), bottom, w, high];
            let leave = move |s: &mut Deck| s.agents.lock().unwrap().leave(id);
            self.sheet.button(p, area, &b, leave)
        }
        for (i, yes) in [true, false].into_iter().enumerate() {
            let b = Button {
                glyph: if yes { "check" } else { "close" },
                name: if yes {
                    t!("agents-allow")
                } else {
                    t!("agents-deny")
                },
                fill: if yes { blue() } else { ink(0.32) },
                key: if yes { "agents-allow" } else { "agents-deny" },
            };
            let area = [i as f32 * (w + 16.), bottom, w, high];
            if yes && !read {
                let there = ((area_high - 14.) / HIGH).floor().max(0.) as usize;
                let text = t!("agents-more", count = lines.len() - there.min(lines.len()));
                p.fill(area, 24., ink(1.).alpha(0.09));
                p.middle([area[0] + 14., bottom, w - 28., high], &text, 28., dim());
                continue;
            }
            self.sheet.button(p, area, &b, move |s| {
                s.agents.lock().unwrap().answer(widget, id, yes)
            })
        }
    }
}
