//! For watching: who is live, one streamer, and where to send viewers.
use super::parts::*;
use super::*;
use chrono::{Local, TimeZone};
use language::dates::Written;

fn open(login: &str) -> impl Fn(&mut Deck) + 'static {
    let url = format!("https://www.twitch.tv/{login}");
    move |_| platform::open_link(&url)
}

/// The day and time of a planned stream.
fn when(at: i64) -> String {
    let Some(at) = Local.timestamp_opt(at, 0).single() else {
        return String::new();
    };
    let days = (at.date_naive() - Local::now().date_naive()).num_days();
    let day = match days {
        0 => t!("dates-today").to_owned(),
        1..7 => at.written("%A"),
        _ => at.written(t!("dates-day-month-short")),
    };
    format!("{day} {}", at.format("%H:%M"))
}

impl View<'_> {
    pub fn live(&self, p: &mut Pen) {
        let name = t!("twitch-live-now");
        let Some(live) = &self.t.live else {
            self.live_head(p, name, 0.);
            return p.middle([0., 0., p.w, p.h], t!("common-connecting"), 30., dim());
        };
        let all: Vec<_> = live.all.iter().collect();
        let Some(first) = all.first() else {
            self.head(p, title(self.item.kind), 0.);
            let area = [4., 60., p.w - 8., p.h - 64.];
            p.lines(area, t!("twitch-nobody-live"), 32., dim(), 3);
            return;
        };
        if p.h >= 430. {
            let more = Self::more(p, all.len());
            let count = t!(
                "twitch-live-of",
                live = all.len(),
                follows = live.follows.max(all.len() as u64)
            );
            let w = width(&count, 28.) + 4.;
            self.live_head(p, name, w + more + 12.);
            p.right([p.w - more - w - 4., 0., w, 48.], &count, 28., dim());
            return self.channels(p, &all, "twitch-live", |s, c| open(&c.login)(s));
        }
        self.live_head(p, name, 0.);
        let fits = (p.w / 170.).floor() as usize;
        if fits > 3 && all.len() > 1 {
            let n = all.len().min(fits);
            let (w, top) = (p.w / n as f32, 60.);
            let d = (p.h - top - 90.).clamp(60., 120.);
            let y = ((p.h - top - d - 76.) / 2.).max(14.);
            for (i, c) in all.iter().take(n).enumerate() {
                let mut cell = Pen::part(p, w, p.h - top);
                let at = [(w - d) / 2., y];
                ring(&mut cell, at, d, mark());
                self.face(&mut cell, at, d, &c.id, &c.name, true);
                cell.middle([4., y + d + 18., w - 8., 40.], &c.name, 28., ink(1.));
                let key = format!("twitch-live-{}", c.login);
                let cell = self.touch(
                    p,
                    cell.done().radius(24. * p.u),
                    &c.name,
                    &key,
                    open(&c.login),
                );
                p.add(el().absolute(i as f32 * w * p.u, top * p.u).child(cell))
            }
            return;
        }
        let count = all.len().to_string();
        let size = (p.h - 90.).clamp(80., 116.);
        let w = width(&count, size) + 26.;
        let top = 56. + (p.h - 56. - size) / 2.;
        p.fit([4., top, w, size], &count, size, ink(1.));
        let room = p.w - w - 8.;
        let area = |y, h| [w + 4., top + y, room, h];
        let middle = size / 2.;
        if all.len() == 1 {
            p.fit(area(0., size), &first.name, 32., ink(1.))
        } else {
            let others = t!("twitch-and-more", count = all.len() - 1);
            p.fit(area(middle - 44., 44.), &first.name, 32., ink(1.));
            p.fit(area(middle, 40.), &others, 28., dim())
        }
    }

    /// The channel that a widget is about. Empty when none was chosen.
    pub fn login(&self) -> String {
        self.s.work.config(self.item.id).unwrap_or_default().0
    }

    pub fn one(&self, p: &mut Pen) {
        let mut login = self.login();
        if self.still && login.is_empty() {
            login = "pixelfern".into()
        }
        let say = |p: &mut Pen, text: &str| {
            p.symbol([(p.w - 60.) / 2., p.h * 0.2], 60., "radio", ink(0.9));
            let area = [8., p.h * 0.2 + 80., p.w - 16., 44.];
            p.lines(area, text, 30., dim(), 3);
        };
        if login.is_empty() {
            return say(p, t!("twitch-choose"));
        }
        let all = &self.t.channels;
        if all.is_empty() {
            return say(p, t!("common-connecting"));
        }
        let Some(c) = all.iter().find(|c| c.login == login) else {
            return say(p, &t!("twitch-no-channel", name = login));
        };
        let on = c.since.is_some();
        let color = if on { red() } else { Color::TRANSPARENT };
        if p.w < 460. {
            let d = (p.h - 110.).clamp(80., 150.).min(p.w - 40.);
            let top = (p.h - d - 72.) / 2.;
            let at = [(p.w - d) / 2., top];
            ring(p, at, d, color);
            self.face(p, at, d, &c.id, &c.name, on);
            p.middle([4., top + d + 24., p.w - 8., 48.], &c.name, 34., ink(1.))
        } else {
            let d = (p.h * 0.4).clamp(90., 150.);
            ring(p, [18., 16.], d, color);
            self.face(p, [18., 16.], d, &c.id, &c.name, on);
            let x = 18. + d + 36.;
            let room = p.w - x - 8.;
            let area = |y, h| [x, y, room, h];
            let middle = 16. + d / 2.;
            let game = if on { &c.game } else { t!("twitch-offline") };
            p.fit(area(middle - 50., 52.), &c.name, 40., ink(1.));
            p.fit(area(middle + 4., 42.), game, 30., dim());
            let y = p.h - 62.;
            match (c.since, c.next) {
                (Some(since), _) => {
                    let s = now() - since;
                    let time = format!("{}:{:02}", s.max(0) / 3600, s.max(0) / 60 % 60);
                    dot(p, 14., y + 24.);
                    p.fit([50., y, 200., 48.], &time, 32., ink(1.));
                    viewers(p, p.w - 14., y, 48., c.viewers);
                }
                (None, Some(next)) => {
                    p.symbol([12., y + 5.], 38., "time", dim());
                    let next = t!("twitch-next", time = when(next));
                    p.fit([66., y, p.w - 74., 48.], &next, 32., ink(1.))
                }
                _ => {}
            }
        }
        let whole = p.area(0., 0., p.w, p.h).radius(24. * p.u);
        let whole = self.touch(p, whole, &c.name, "twitch-open", open(&c.login));
        p.add(whole)
    }

    pub fn raid(&self, p: &mut Pen) {
        let watching = self.t.mine.as_ref().map_or(0, |m| m.viewers);
        let others = self.t.others();
        if let Some(raid) = &self.t.raid {
            self.head(p, t!("twitch-raid"), 0.);
            let text = t!("twitch-raid-starts", name = raid.name.as_str());
            let middle = p.h / 2.;
            p.middle([8., middle - 110., p.w - 16., 48.], &text, 34., dim());
            p.middle(
                [8., middle - 60., p.w - 16., 120.],
                &left(raid.at),
                104.,
                ink(1.),
            );
            if self.acts() {
                let stay = Button {
                    glyph: "",
                    name: t!("twitch-raid-stay"),
                    fill: ink(0.32),
                    key: "twitch-stay".into(),
                };
                let area = [0., p.h - 120., p.w, 116.];
                self.button(p, area, &stay, order(json!({"op":"stay"})))
            }
            return;
        }
        let target = self.t.target.as_ref();
        if let Some(c) = target.and_then(|id| others.iter().find(|c| c.id == *id)) {
            return self.send(p, c, watching);
        }
        let count = t!("twitch-watching", count = short(watching));
        let more = Self::more(p, others.len());
        let w = (width(&count, 28.) + 4.).min(p.w * 0.45);
        self.head(p, t!("twitch-raid-title"), w + more + 12.);
        p.right([p.w - more - w - 4., 0., w, 48.], &count, 28., dim());
        if others.is_empty() {
            let area = [4., 80., p.w - 8., 44.];
            p.lines(area, t!("twitch-nobody-live"), 32., dim(), 3);
            return;
        }
        self.channels(p, &others, "twitch-raid", |s, c| {
            act(s, |hub| hub.twitch.target = Some(c.id.clone()))
        })
    }

    /// The last look before the viewers leave.
    fn send(&self, p: &mut Pen, c: &Channel, watching: u64) {
        self.head(p, t!("twitch-raid"), 0.);
        let bottom = p.h - 124.;
        let room = bottom - HEAD;
        let d = (room - 130.).clamp(80., 168.);
        let top = HEAD + (room - d - 118.) / 2.;
        let at = [(p.w - d) / 2., top];
        ring(p, at, d, mark());
        self.face(p, at, d, &c.id, &c.name, true);
        p.middle([8., top + d + 20., p.w - 16., 56.], &c.name, 48., ink(1.));
        let count = t!("twitch-watching", count = short(c.viewers));
        let about = if c.game.is_empty() {
            count
        } else {
            format!("{}, {count}", c.game)
        };
        p.middle([8., top + d + 76., p.w - 16., 42.], &about, 30., dim());
        if !self.acts() {
            return;
        }
        let back = Button {
            glyph: "",
            name: t!("common-back"),
            fill: ink(0.32),
            key: "twitch-back".into(),
        };
        self.button(p, [0., bottom + 4., 200., 116.], &back, |s| {
            act(s, |hub| hub.twitch.target = None)
        });
        let name = t!("twitch-raid-hold", count = watching);
        let go = Button {
            glyph: "",
            name: &name,
            fill: blue(),
            key: String::new(),
        };
        let button = face(p, [216., bottom + 4., p.w - 216., 116.], &go);
        if self.still {
            return p.add(button);
        }
        let v = json!({"op":"raid","channel":c.id,"name":c.name});
        let button = button.role("button").focusable(true);
        let key = format!("twitch-send-{}", self.item.id);
        p.add(flair::hold(button, &key, 28. * p.u, move |s| {
            act(s, |hub| {
                hub.twitch.target = None;
                hub.to_twitch(v.clone())
            })
        }))
    }
}
