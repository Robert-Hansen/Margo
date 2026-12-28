//! A chat, with short answers to touch. In the person's own one messages can be touched too.
use super::parts::*;
use super::*;

const SIZE: f32 = 32.;
const LINE: f32 = 42.;
const BUTTON: f32 = 96.;
/// The width of a button beside the title, and where the messages start below it.
const CORNER: f32 = 88.;
const TOP: f32 = 88.;

/// Shows another chat in a widget. The messages to choose from stay.
fn go(s: &mut Deck, widget: u64, login: &str) {
    let mut kept = Kept::read(&s.work.config(widget).unwrap_or_default().0);
    kept.channel = login.into();
    {
        let t = &mut s.links.lock().unwrap().twitch;
        // The own chat goes without a name, as in the settings.
        if t.is_mine(login) {
            kept.channel.clear()
        }
        t.choosing = None;
        t.back = None
    }
    s.work.set(widget, kept.saved(), 0);
    s.work.save();
}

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
        let Kept {
            channel: mut login,
            messages,
            ..
        } = Kept::read(&self.login());
        if self.still && login.is_empty() {
            login = "bramble".into()
        }
        let mine = self.t.is_mine(&login);
        // A chat that was just chosen is known from the list first.
        let listed = || self.t.others().into_iter().find(|c| c.login == login);
        let channel = self.t.channel(&login).or_else(listed);
        let name = match channel {
            _ if mine => t!("twitch-my-chat").to_owned(),
            Some(c) => c.name.clone(),
            None => login.clone(),
        };
        let bar = self.t.barred(&login);
        let shut = match bar {
            Some(Bar::Banned) => Some(t!("twitch-banned")),
            Some(Bar::Closed) => Some(t!("twitch-chat-closed")),
            _ => None,
        };
        if p.h < 250. {
            return self.newest(p, &login, &name, channel, shut);
        }
        let ready = self.acts() && self.t.ready();
        if ready && self.t.choosing == Some(self.item.id) {
            return self.choose(p, &login, &name, channel);
        }
        let writes = ready && shut.is_none();
        if writes && self.t.picking == Some(self.item.id) {
            return self.pick(p, &login, &messages);
        }
        // Its buttons need room.
        let touch = writes && p.h >= 380.;
        if let Some((line, after)) = self.t.held(&login).filter(|_| touch) {
            return self.held(p, &login, line, after, mine);
        }
        let mut end = p.w - 4.;
        if writes {
            let id = self.item.id;
            self.corner(
                p,
                0,
                "chat",
                t!("twitch-say-title"),
                "twitch-pick",
                move |s| {
                    act(s, |hub| {
                        hub.twitch.held = None;
                        hub.twitch.choosing = None;
                        hub.twitch.picking = Some(id)
                    })
                },
            );
            end -= CORNER + 20.
        }
        if let Some(c) = channel.filter(|c| c.since.is_some()) {
            end = viewers(p, end, 6., 48., c.viewers) - 34.;
            dot(p, end, 30.);
            end -= 14.
        }
        let id = channel.map_or("", |c| &c.id);
        if let Some(note) = &self.t.note {
            p.fit([4., 6., end - 4., 48.], &note.1, 34., ink(1.))
        } else if ready {
            self.whose(p, end, id, &name)
        } else {
            self.face(p, [4., 0.], 60., id, &name, true);
            p.fit([84., 6., end - 84., 48.], &name, 34., ink(1.))
        }
        if let Some(text) = shut {
            let y = f32::midpoint(TOP, p.h) - 70.;
            p.symbol([(p.w - 56.) / 2., y], 56., "caution", dim());
            for (i, line) in flow(text, 30., 0., p.w - 16.).iter().enumerate() {
                let y = y + 76. + i as f32 * 40.;
                p.middle([8., y, p.w - 16., 40.], line, 30., ink(1.))
            }
            return;
        }
        let mut area = [TOP, p.h];
        if bar.is_some() {
            area[1] -= self.timeout(p, &login)
        }
        let lines = self.t.lines(&login);
        if lines.is_empty() {
            let text = self.quiet(&login, channel);
            p.middle([8., TOP, p.w - 16., area[1] - TOP], &text, 30., dim())
        } else if self.still {
            let lines: Vec<_> = lines.iter().collect();
            self.messages(p, &login, &lines, area, touch)
        } else {
            self.log(p, &login, lines, area, touch)
        }
    }

    /// Why there is no message: nobody wrote one, or there is no such channel.
    fn quiet(&self, login: &str, channel: Option<&Channel>) -> String {
        if channel.is_none() && self.t.named && !self.t.is_mine(login) {
            t!("twitch-no-channel", name = login)
        } else {
            t!("twitch-chat-quiet").into()
        }
    }

    /// The picture and the name of the streamer. A tap shows the other chats.
    fn whose(&self, p: &mut Pen, end: f32, id: &str, name: &str) {
        let (h, d) = (80., 56.);
        let w = (width(name, 34.) + d + 84.).min(end - 8.);
        let mut part = Pen::part(p, w, h);
        part.fill([0., 0., w, h], 24., ink(0.32));
        self.face(&mut part, [12., 12.], d, id, name, true);
        part.fit([d + 26., 16., w - d - 76., 48.], name, 34., ink(1.));
        part.symbol([w - 42., 27.], 26., "disclosure", dim());
        let widget = self.item.id;
        let part = part.done().radius(24. * p.u);
        let part = self.touch(p, part, t!("twitch-whose-chat"), "twitch-whose", move |s| {
            act(s, |hub| {
                hub.twitch.held = None;
                hub.twitch.picking = None;
                hub.twitch.choosing = Some(widget)
            })
        });
        p.add(el().absolute(0., -8. * p.u).child(part))
    }

    /// The chats to choose from: the open one, the person's own, and who is live.
    fn choose(&self, p: &mut Pen, login: &str, name: &str, channel: Option<&Channel>) {
        self.corner(
            p,
            0,
            "close",
            t!("common-close"),
            "twitch-whose-close",
            |s| act(s, |hub| hub.twitch.choosing = None),
        );
        let title = t!("twitch-whose-chat");
        p.fit([4., 6., p.w - CORNER - 24., 48.], title, 34., ink(1.));
        let mine = self.t.is_mine(login);
        let own = Channel {
            id: self.t.me.id.clone(),
            login: self.t.me.login.clone(),
            name: t!("twitch-my-chat").into(),
            ..Default::default()
        };
        let now = channel.cloned().unwrap_or_else(|| Channel {
            login: login.into(),
            name: name.into(),
            ..Default::default()
        });
        let mut all = Vec::new();
        if !mine {
            let live = now.since.is_some();
            all.push(Row {
                to: &now,
                about: if live {
                    &now.game
                } else {
                    t!("twitch-offline")
                },
                on: true,
            })
        }
        all.push(Row {
            to: &own,
            about: t!("twitch-own-channel"),
            on: mine,
        });
        let others = self.t.others().into_iter().filter(|c| c.login != login);
        all.extend(others.map(|to| Row {
            to,
            about: &to.game,
            on: false,
        }));
        let widget = self.item.id;
        let area = [TOP, p.h - TOP];
        let whole = self.rows(p, &all, area, "twitch-whose-is", move |s, c| {
            go(s, widget, &c.login)
        });
        let text = match &self.t.live {
            None => return self.wait(p, |p| p.rows(TOP + whole + 10., &ROWS)),
            Some(live) if live.all.is_empty() => t!("twitch-nobody-live"),
            Some(_) => return,
        };
        let y = TOP + whole + 20.;
        if y + 80. <= p.h {
            p.lines([8., y, p.w - 16., 40.], text, 30., dim(), 2);
        }
    }

    /// One message, and how high it is.
    fn line(&self, p: &Pen, login: &str, line: &Line, touch: bool, most: f32) -> (El, f32) {
        let w = p.w - 16.;
        let said = Said::new(line, SIZE, w);
        let high = if touch {
            said.high().max(TOUCH - 12.) + 12.
        } else {
            said.high() + 16.
        };
        let mut part = Pen::part(p, p.w, high.min(most));
        let start = ((high - said.high()) / 2.).max(0.);
        said.draw(&mut part, 8., start, w);
        let part = part.done().clip_rounded(20. * p.u);
        if !touch {
            return (part, high);
        }
        let (login, id) = (login.to_owned(), line.id.clone());
        let key = format!("twitch-line-{}", line.id);
        let part = self.touch(p, part, &line.text, &key, move |s| {
            act(s, |hub| hub.twitch.hold(&login, &id))
        });
        (part, high)
    }

    /// As many messages as fit, the newest at the bottom.
    fn messages(&self, p: &mut Pen, login: &str, lines: &[&Line], area: [f32; 2], touch: bool) {
        let [top, mut y] = area;
        for (i, line) in lines.iter().rev().enumerate() {
            let (part, high) = self.line(p, login, line, touch, y - top);
            // The newest one shows its start, even where there is no room for all of it.
            if y - high < top && i > 0 {
                return;
            }
            y -= high;
            p.add(el().absolute(0., y.max(top) * p.u).child(part));
            if y < top {
                return;
            }
        }
    }

    /// All messages. The newest stays in sight until a finger scrolls to older ones.
    fn log(&self, p: &mut Pen, login: &str, lines: &[Line], [top, bottom]: [f32; 2], touch: bool) {
        let room = bottom - top;
        let all: Vec<_> = lines
            .iter()
            .map(|l| self.line(p, login, l, touch, f32::INFINITY))
            .collect();
        let whole: f32 = all.iter().map(|l| l.1).sum();
        let mut y = (room - whole).max(0.);
        let mut inside = el().size(p.w * p.u, whole.max(room) * p.u);
        for (part, high) in all {
            inside = inside.child(el().absolute(0., y * p.u).child(part));
            y += high
        }
        let (id, channel) = (self.item.id, login.to_owned());
        let list = col()
            .size(p.w * p.u, room * p.u)
            .scroll(rune::ScrollSpec::stick_bottom())
            .scroll_edge_fade(40. * p.u)
            .on_scroll_tail_gap_if(LINE * p.u, move |s: &mut Deck, away| {
                let mut hub = s.links.lock().unwrap();
                hub.twitch.scrolled(id, &channel, away)
            })
            .key(format!("twitch-chat-{id}-{login}-{}", self.t.turn))
            .child(inside);
        p.add(el().absolute(0., top * p.u).child(list));
        let Some(newer) = self.t.newer(id, login) else {
            return;
        };
        let name = t!("twitch-newest", count = newer);
        let b = Button {
            glyph: "disclosure",
            name: &name,
            fill: blue(),
            key: "twitch-newest".into(),
        };
        let w = (width(&name, 30.) + 130.).min(p.w);
        let area = [(p.w - w) / 2., bottom - 88., w, 80.];
        self.button(p, area, &b, |s| act(s, |hub| hub.twitch.catch_up()))
    }

    /// Says that there is a timeout, until a tap or a message of the person. Returns how
    /// much room it takes.
    fn timeout(&self, p: &mut Pen, login: &str) -> f32 {
        let text = t!("twitch-timed-out");
        let lines = flow(text, 28., 0., p.w - 148.);
        let h = (lines.len() as f32 * 38. + 24.).max(TOUCH);
        let mut part = Pen::part(p, p.w, h);
        part.fill([0., 0., p.w, h], 24., ink(0.32));
        part.symbol([22., (h - 36.) / 2.], 36., "time", ink(0.95));
        part.symbol([p.w - 52., (h - 30.) / 2.], 30., "close", dim());
        let top = (h - lines.len() as f32 * 38.) / 2.;
        for (i, line) in lines.iter().enumerate() {
            let area = [76., top + i as f32 * 38., p.w - 140., 38.];
            part.text(area, line, 28., ink(1.))
        }
        let login = login.to_owned();
        let part = part.done().radius(24. * p.u);
        let part = self.touch(p, part, text, "twitch-timed-out", move |s| {
            act(s, |hub| hub.twitch.unbar(&login))
        });
        p.add(el().absolute(0., (p.h - h) * p.u).child(part));
        h + 12.
    }

    /// A button beside the title, counted from the right.
    fn corner(
        &self,
        p: &mut Pen,
        place: usize,
        glyph: &str,
        name: &str,
        key: &str,
        f: impl Fn(&mut Deck) + 'static,
    ) {
        let b = Button {
            glyph,
            name,
            fill: ink(0.32),
            key: key.into(),
        };
        let x = p.w - CORNER - place as f32 * (CORNER + 12.);
        self.button(p, [x, -8., CORNER, 80.], &b, f)
    }

    /// The person's own messages, to send one with a tap. A finger scrolls to the rest.
    fn pick(&self, p: &mut Pen, login: &str, messages: &[String]) {
        let to = login.to_owned();
        self.corner(
            p,
            0,
            "close",
            t!("common-close"),
            "twitch-pick-close",
            |s| act(s, |hub| hub.twitch.picking = None),
        );
        self.corner(p, 1, "pen", t!("twitch-write"), "twitch-write", move |s| {
            act(s, |hub| hub.twitch.write(&to, None))
        });
        let room = p.w - 2. * CORNER - 44.;
        p.fit([4., 6., room, 48.], t!("twitch-say-title"), 34., ink(1.));
        let high = p.h - TOP;
        if messages.is_empty() {
            let area = [4., TOP, p.w - 8., 40.];
            p.lines(area, t!("twitch-messages-none"), 30., dim(), 3);
            return;
        }
        let (gap, side, size) = (12., 24., 30.);
        let across = ((p.w + gap) / (300. + gap)).floor().clamp(1., 4.) as usize;
        let w = (p.w - gap * (across - 1) as f32) / across as f32;
        let mut parts = Vec::new();
        let mut y = 0.;
        for (r, some) in messages.chunks(across).enumerate() {
            let broken: Vec<_> = some
                .iter()
                .map(|m| flow(m, size, 0., w - 2. * side))
                .collect();
            let most = broken.iter().map(Vec::len).max().unwrap_or(1) as f32;
            let h = (most * 40. + 32.).max(84.);
            for (i, lines) in broken.iter().enumerate() {
                let mut part = Pen::part(p, w, h);
                part.fill([0., 0., w, h], 28., ink(0.32));
                let top = (h - lines.len() as f32 * 40.) / 2.;
                for (n, line) in lines.iter().enumerate() {
                    let area = [side, top + n as f32 * 40., w - side, 40.];
                    part.text(area, line, size, ink(1.))
                }
                let say = json!({"op":"say","channel":login,"text":some[i]});
                let key = format!("twitch-say-{}", r * across + i);
                let part = part.done().radius(28. * p.u);
                let part = self.touch(p, part, &some[i], &key, move |s| {
                    act(s, |hub| {
                        hub.twitch.picking = None;
                        hub.to_twitch(say.clone())
                    })
                });
                let x = i as f32 * (w + gap);
                parts.push(el().absolute(x * p.u, y * p.u).child(part))
            }
            y += h + gap
        }
        self.list(p, "twitch-pick-list", [TOP, high], y - gap, parts)
    }

    /// A message that was touched, below what the same person wrote before. The chat waits.
    fn held(&self, p: &mut Pen, login: &str, line: &Line, after: usize, mine: bool) {
        let (top, bottom) = (TOP, p.h - BUTTON - 16.);
        let close = t!("common-close");
        self.corner(p, 0, "close", close, "twitch-held-close", |s| {
            act(s, |hub| hub.twitch.held = None)
        });
        let mut room = p.w - CORNER - 32.;
        if !line.login.is_empty() {
            let page = t!("twitch-open-page");
            let f = watch::open(&line.login);
            self.corner(p, 1, "out", page, "twitch-person", f);
            room -= CORNER + 12.
        }
        p.fit([4., 6., room, 48.], &line.name, 34., name_color(line));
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
        let older = &lines[..lines.len() - after - 1];
        let older: Vec<_> = older.iter().filter(|l| l.user == line.user).collect();
        if y - 8. > top + LINE {
            self.messages(p, login, &older, [top, y - 8.], false)
        }
        // Only the owner of a chat may delete from it.
        let own = line.user == self.t.me.id;
        let user = json!({"op":"timeout","user":line.user});
        let gone = json!({"op":"delete","message":line.id});
        let (channel, to) = (login.to_owned(), (line.id.clone(), line.name.clone()));
        let n = match (mine, own) {
            (false, _) => 1.,
            (true, true) => 2.,
            (true, false) => 3.,
        };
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
        if !mine {
            return;
        }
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
    fn newest(
        &self,
        p: &mut Pen,
        login: &str,
        name: &str,
        channel: Option<&Channel>,
        shut: Option<&str>,
    ) {
        let d = 88_f32.min(p.h - 24.);
        let id = channel.map_or("", |c| &c.id);
        self.face(p, [8., (p.h - d) / 2.], d, id, name, true);
        let mut end = p.w - 8.;
        if let Some(c) = channel.filter(|c| c.since.is_some()) {
            end = viewers(p, end, 0., p.h, c.viewers) - 24.
        }
        let x = d + 40.;
        let w = end - x;
        if let Some(text) = shut {
            return p.fit([x, 0., w, p.h], text, 32., dim());
        }
        let Some(line) = self.t.lines(login).last() else {
            return p.fit([x, 0., w, p.h], &self.quiet(login, channel), 32., dim());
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
