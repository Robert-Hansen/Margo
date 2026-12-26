//! A chat, with short answers to touch. In the person's own one messages can be touched too.
use super::parts::*;
use super::*;

const SIZE: f32 = 32.;
const LINE: f32 = 42.;
const BUTTON: f32 = 96.;

/// One message, broken into lines.
struct Said<'a> {
    line: &'a Line,
    /// How much of the first line the name takes.
    name: f32,
    text: Vec<String>,
}

impl<'a> Said<'a> {
    fn new(line: &'a Line, size: f32, w: f32) -> Self {
        let name = (width(&line.name, size) + size * 0.5).min(w * 0.6);
        Self {
            line,
            name,
            text: flow(&line.text, size, name, w),
        }
    }

    fn high(&self) -> f32 {
        self.text.len() as f32 * LINE
    }

    fn draw(&self, p: &mut Pen, x: f32, y: f32, w: f32) {
        let area = [x, y, self.name - SIZE * 0.4, LINE];
        p.fit(area, &self.line.name, SIZE, name_color(self.line));
        for (i, text) in self.text.iter().enumerate() {
            let x = if i == 0 { x + self.name } else { x };
            p.text([x, y + i as f32 * LINE, w, LINE], text, SIZE, ink(1.))
        }
    }
}

impl View<'_> {
    pub fn chat(&self, p: &mut Pen) {
        let mut login = self.login();
        if self.still && login.is_empty() {
            login = "bramble".into()
        }
        let mine = self.t.is_mine(&login);
        let channel = self.t.channel(&login);
        let name = match channel {
            _ if mine => t!("twitch-my-chat").to_owned(),
            Some(c) => c.name.clone(),
            None => login.clone(),
        };
        if p.h < 250. {
            return self.newest(p, &login, &name, channel);
        }
        let d = 60.;
        let id = channel.map_or("", |c| &c.id);
        self.face(p, [4., 0.], d, id, &name, true);
        let mut end = p.w - 4.;
        if let Some(c) = channel.filter(|c| c.since.is_some()) {
            end = viewers(p, end, 6., 48., c.viewers) - 34.;
            dot(p, end, 30.);
            end -= 14.
        }
        let title = self.t.note.as_ref().map_or(name.as_str(), |n| &n.1);
        p.fit([d + 24., 6., end - d - 24., 48.], title, 34., ink(1.));
        let top = 76.;
        let answers = self.acts() && p.h >= 380. && self.t.ready();
        let bottom = if answers { p.h - BUTTON - 16. } else { p.h };
        // Only the owner of a chat may delete from it.
        let held = self.t.held(&login).filter(|_| mine && answers);
        if let Some((line, after)) = held {
            self.held(p, &login, line, after, [top, bottom]);
            return;
        }
        let lines = self.t.lines(&login);
        if lines.is_empty() {
            let text = t!("twitch-chat-quiet");
            p.middle([0., top, p.w, bottom - top], text, 30., dim())
        }
        self.messages(p, &login, lines, [top, bottom], mine && answers);
        if answers {
            self.answers(p, &login, bottom + 16.)
        }
    }

    /// As many messages as fit, the newest at the bottom.
    fn messages(&self, p: &mut Pen, login: &str, lines: &[Line], area: [f32; 2], touch: bool) {
        let [top, mut y] = area;
        let w = p.w - 16.;
        for (i, line) in lines.iter().rev().enumerate() {
            let said = Said::new(line, SIZE, w);
            let high = if touch {
                said.high().max(TOUCH - 12.) + 12.
            } else {
                said.high() + 16.
            };
            // The newest one shows its start, even where there is no room for all of it.
            if y - high < top && i > 0 {
                return;
            }
            let mut part = Pen::part(p, p.w, high.min(y - top));
            let start = ((high - said.high()) / 2.).max(0.);
            said.draw(&mut part, 8., start, w);
            y -= high;
            let part = part.done().clip_rounded(20. * p.u);
            let part = if touch {
                let (login, id) = (login.to_owned(), line.id.clone());
                let key = format!("twitch-line-{}", line.id);
                self.touch(p, part, &line.text, &key, move |s| {
                    act(s, |hub| hub.twitch.hold(&login, &id))
                })
            } else {
                part
            };
            p.add(el().absolute(0., y.max(top) * p.u).child(part));
            if y < top {
                return;
            }
        }
    }

    fn answers(&self, p: &mut Pen, login: &str, y: f32) {
        let pen = 120.;
        let gap = 16.;
        let words = [
            t!("twitch-say-gg"),
            t!("twitch-say-hello"),
            t!("twitch-say-haha"),
        ];
        let room = p.w - pen;
        let n = (room / 150.).floor().min(3.) as usize;
        let w = (room - gap * n as f32) / n as f32;
        for (i, word) in words.into_iter().take(n).enumerate() {
            let b = Button {
                glyph: "",
                name: word,
                fill: ink(0.32),
                key: format!("twitch-say-{i}"),
            };
            let area = [i as f32 * (w + gap), y, w, BUTTON];
            let say = json!({"op":"say","channel":login,"text":word});
            self.button(p, area, &b, order(say))
        }
        let write = Button {
            glyph: "pen",
            name: t!("twitch-write"),
            fill: blue(),
            key: "twitch-write".into(),
        };
        let area = [p.w - pen, y, pen - 1., BUTTON];
        let login = login.to_owned();
        self.button(p, area, &write, move |s| {
            act(s, |hub| hub.twitch.write(&login, None))
        })
    }

    /// The chat stands still while one of its messages is touched.
    fn held(&self, p: &mut Pen, login: &str, line: &Line, after: usize, [top, bottom]: [f32; 2]) {
        let w = p.w - 32.;
        let said = Said::new(line, SIZE, w);
        let mut y = bottom;
        if after > 0 {
            y -= 44.;
            let text = t!("twitch-newer", count = after);
            p.fit([8., y, p.w - 16., 38.], &text, 28., dim())
        }
        let high = (said.high() + 24.).min(y - top - 8.);
        y -= high + 8.;
        let mut part = Pen::part(p, p.w, high);
        part.fill([0., 0., p.w, high], 24., ink(0.32));
        said.draw(&mut part, 16., 12., w);
        let (channel, id) = (login.to_owned(), line.id.clone());
        let part = self.touch(
            p,
            part.done().clip_rounded(24. * p.u),
            &line.text,
            "twitch-held",
            move |s| act(s, |hub| hub.twitch.hold(&channel, &id)),
        );
        p.add(el().absolute(0., y * p.u).child(part));
        let lines = self.t.lines(login);
        let older = lines.len() - after - 1;
        // Those before it stay where they were, but cannot be touched now.
        if y - 8. > top + LINE {
            self.messages(p, login, &lines[..older], [top, y - 8.], false)
        }
        let own = line.user == self.t.me.id;
        let user = json!({"op":"timeout","user":line.user});
        let gone = json!({"op":"delete","message":line.id});
        let (channel, to) = (login.to_owned(), (line.id.clone(), line.name.clone()));
        let n = if own { 2. } else { 3. };
        let w = (p.w - 16. * (n - 1.)) / n;
        let y = bottom + 16.;
        let button = |glyph, name, fill, key: &str| Button {
            glyph,
            name,
            fill,
            key: key.into(),
        };
        let reply = button("reply", t!("twitch-reply"), blue(), "twitch-reply");
        self.button(p, [0., y, w, BUTTON], &reply, move |s| {
            act(s, |hub| hub.twitch.write(&channel, Some(to.clone())))
        });
        let send = |v: Value| {
            move |s: &mut Deck| {
                act(s, |hub| {
                    hub.twitch.held = None;
                    hub.to_twitch(v.clone())
                })
            }
        };
        if !own {
            let quiet = button("time", t!("twitch-time-out"), ink(0.32), "twitch-timeout");
            self.button(p, [w + 16., y, w, BUTTON], &quiet, send(user))
        }
        let delete = button("trash", t!("common-delete"), ink(0.32), "twitch-delete");
        self.button(p, [p.w - w, y, w, BUTTON], &delete, send(gone))
    }

    /// Only the last message, for a low widget.
    fn newest(&self, p: &mut Pen, login: &str, name: &str, channel: Option<&Channel>) {
        let d = 88_f32.min(p.h - 24.);
        let id = channel.map_or("", |c| &c.id);
        self.face(p, [8., (p.h - d) / 2.], d, id, name, true);
        let mut end = p.w - 8.;
        if let Some(c) = channel.filter(|c| c.since.is_some()) {
            end = viewers(p, end, 0., p.h, c.viewers) - 24.
        }
        let x = d + 40.;
        let w = end - x;
        let Some(line) = self.t.lines(login).last() else {
            return p.fit([x, 0., w, p.h], t!("twitch-chat-quiet"), 32., dim());
        };
        // Letters get smaller until the whole message can be read.
        let mut size = 44.;
        let mut said = Said::new(line, size, w);
        while said.text.len() as f32 * size * 1.28 > p.h && size > 22. {
            size -= 2.;
            said = Said::new(line, size, w)
        }
        let high = size * 1.28;
        let top = ((p.h - said.text.len() as f32 * high) / 2.).max(0.);
        let area = [x, top, said.name - size * 0.4, high];
        p.fit(area, &line.name, size, name_color(line));
        for (i, text) in said.text.iter().enumerate() {
            let y = top + i as f32 * high;
            if y + high > p.h + 4. {
                break;
            }
            let from = if i == 0 { x + said.name } else { x };
            p.text([from, y, end - from, high], text, size, ink(1.))
        }
    }
}
