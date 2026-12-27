//! For watching: who is live, one streamer, and where to send viewers.
use super::parts::*;
use super::*;
use chrono::{Local, TimeZone};
use language::dates::Written;

pub fn open(login: &str) -> impl Fn(&mut Deck) + 'static {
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

/// Below this height, widgets put things beside each other.
const LOW: f32 = 520.;

impl View<'_> {
    pub fn live(&self, p: &mut Pen) {
        let name = t!("twitch-live-now");
        let Some(live) = &self.t.live else {
            self.live_head(p, name, 0.);
            return self.wait(p, |p| p.rows(HEAD, &ROWS));
        };
        let all: Vec<_> = live.all.iter().collect();
        if all.is_empty() {
            self.head(p, title(self.item.kind), 0.);
            let area = [4., 60., p.w - 8., p.h - 64.];
            p.lines(area, t!("twitch-nobody-live"), 32., dim(), 3);
            return;
        }
        let follows = live.follows.max(all.len() as u64);
        let count = if p.w < 520. {
            all.len().to_string()
        } else {
            t!("twitch-live-of", live = all.len(), follows = follows)
        };
        let w = width(&count, 28.) + 4.;
        self.live_head(p, name, w + 12.);
        p.right([p.w - w - 4., 0., w, 48.], &count, 28., dim());
        self.channels(p, &all, "twitch-live", |s, c| open(&c.login)(s))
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
        if all.is_empty() && !self.t.named {
            return self.wait(p, Self::soon_one);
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

    /// The shape of one streamer.
    fn soon_one(p: &mut Pen) {
        if p.w < 460. {
            let d = (p.h - 110.).clamp(80., 150.).min(p.w - 40.);
            let top = (p.h - d - 72.) / 2.;
            p.bone([(p.w - d) / 2., top, d, d], d / 2.);
            return p.bar([p.w * 0.2, top + d + 24., p.w * 0.6, 48.], 34.);
        }
        let d = (p.h * 0.4).clamp(90., 150.);
        p.bone([18., 16., d, d], d / 2.);
        let (x, middle) = (d + 54., 16. + d / 2.);
        let room = p.w - x - 8.;
        p.bar([x, middle - 50., room * 0.7, 52.], 40.);
        p.bar([x, middle + 4., room * 0.5, 42.], 30.);
        p.bar([14., p.h - 62., p.w * 0.4, 48.], 32.)
    }

    pub fn raid(&self, p: &mut Pen) {
        let watching = self.t.mine.as_ref().map_or(0, |m| m.viewers);
        let others = self.t.others();
        if let Some(raid) = &self.t.raid {
            return self.leaving(p, raid);
        }
        let target = self.t.target.as_ref();
        if let Some(c) = target.and_then(|id| others.iter().find(|c| c.id == *id)) {
            return self.send(p, c, watching);
        }
        // Beside a short title there is room for the number alone.
        let taken = if self.t.mine.is_none() {
            0.
        } else if p.w < 560. {
            p.w - viewers(p, p.w - 4., 0., 48., watching)
        } else {
            let count = t!("twitch-watching", count = short(watching));
            let w = width(&count, 28.) + 4.;
            p.right([p.w - w - 4., 0., w, 48.], &count, 28., dim());
            w
        };
        self.head(p, t!("twitch-raid-title"), taken + 12.);
        if self.t.live.is_none() {
            return self.wait(p, |p| p.rows(HEAD, &ROWS));
        }
        if others.is_empty() {
            let area = [4., 80., p.w - 8., 44.];
            p.lines(area, t!("twitch-nobody-live"), 32., dim(), 3);
            return;
        }
        self.channels(p, &others, "twitch-raid", |s, c| {
            act(s, |hub| hub.twitch.target = Some(c.id.clone()))
        })
    }

    /// The time until the viewers leave.
    fn leaving(&self, p: &mut Pen, raid: &Raid) {
        let low = p.h < LOW;
        let button = if self.acts() {
            (p.h * 0.22).clamp(84., 116.)
        } else {
            0.
        };
        let mut top = 0.;
        if !low {
            self.head(p, t!("twitch-raid"), 0.);
            top = HEAD
        }
        let room = p.h - top - button - 12.;
        let size = (room - 60.).clamp(60., 120.);
        let y = top + (room - size - 48.) / 2.;
        let text = t!("twitch-raid-starts", name = raid.name.as_str());
        p.middle([8., y, p.w - 16., 48.], &text, 34., dim());
        let area = [8., y + 48., p.w - 16., size];
        p.middle(area, &left(raid.at), size * 0.87, ink(1.));
        if self.acts() {
            let stay = Button {
                glyph: "",
                name: t!("twitch-raid-stay"),
                fill: ink(0.32),
                key: "twitch-stay".into(),
            };
            let area = [0., p.h - button, p.w, button];
            self.button(p, area, &stay, order(json!({"op":"stay"})))
        }
    }

    /// The last look before the viewers leave.
    fn send(&self, p: &mut Pen, c: &Channel, watching: u64) {
        let low = p.h < LOW;
        let button = (p.h * 0.22).clamp(84., 116.);
        let bottom = p.h - button;
        let count = t!("twitch-watching", count = short(c.viewers));
        let room = if low { p.w * 0.6 } else { p.w - 16. };
        let whole = format!("{}, {count}", c.game);
        let about = if c.game.is_empty() || width(&whole, 22.) > room {
            count
        } else {
            whole
        };
        if low {
            // The picture stands beside the name, because there is no room above it.
            let room = bottom - 12.;
            let d = (room - 44.).clamp(68., 130.).min(p.w * 0.3);
            let at = [16., (room - d) / 2.];
            ring(p, at, d, mark());
            self.face(p, at, d, &c.id, &c.name, true);
            let x = d + 48.;
            let (y, w) = (room / 2., p.w - x - 8.);
            let about = self.t.note.as_ref().map_or(&about, |n| &n.1);
            p.fit([x, y - 52., w, 54.], &c.name, 42., ink(1.));
            p.fit([x, y + 4., w, 40.], about, 28., dim())
        } else {
            self.head(p, t!("twitch-raid"), 0.);
            let room = bottom - 8. - HEAD;
            let d = (room - 130.).clamp(80., 168.);
            let top = HEAD + (room - d - 118.) / 2.;
            let at = [(p.w - d) / 2., top];
            ring(p, at, d, mark());
            self.face(p, at, d, &c.id, &c.name, true);
            p.middle([8., top + d + 20., p.w - 16., 56.], &c.name, 48., ink(1.));
            p.middle([8., top + d + 76., p.w - 16., 42.], &about, 30., dim())
        }
        if !self.acts() {
            return;
        }
        let side = if p.w < 560. { 84. } else { 200. };
        let back = Button {
            glyph: if p.w < 560. { "left" } else { "" },
            name: t!("common-back"),
            fill: ink(0.32),
            key: "twitch-back".into(),
        };
        self.button(p, [0., bottom, side, button], &back, |s| {
            act(s, |hub| hub.twitch.target = None)
        });
        let mut name = t!("twitch-raid-hold", count = watching);
        if width(&name, 26.) > p.w - side - 32. {
            name = t!("twitch-raid-hold-short").into()
        }
        let go = Button {
            glyph: "",
            name: &name,
            fill: blue(),
            key: String::new(),
        };
        let button = face(p, [side + 12., bottom, p.w - side - 12., button], &go);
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
