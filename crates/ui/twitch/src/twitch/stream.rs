//! For the person's own stream: how it does, what happened, and its ads.
use super::parts::*;
use super::*;
use rune::{LineCap, Shape, canvas};

/// How long the ads of one touch are, in seconds.
const AD: i64 = 60;

/// The viewers of the last hour.
fn graph(p: &mut Pen, [x, y, w, h]: [f32; 4], trail: &[u64]) {
    let most = trail.iter().max().copied().unwrap_or(0).max(1) as f32;
    if trail.len() < 2 || w < 20. || h < 20. {
        return;
    }
    let step = w / (trail.len() - 1) as f32;
    let points: Vec<_> = trail
        .iter()
        .enumerate()
        .map(|(i, n)| [i as f32 * step, h - (h - 8.) * *n as f32 / most].map(|v| v * p.u))
        .collect();
    let mut under = points.clone();
    under.extend([[w, h], [0., h]].map(|at| at.map(|v| v * p.u)));
    let shape = Shape::new().fill(under, mark().alpha(0.3)).stroke_with(
        points,
        false,
        5. * p.u,
        LineCap::Round,
        mark(),
    );
    p.add(
        canvas(shape)
            .absolute(x * p.u, y * p.u)
            .size(w * p.u, h * p.u),
    )
}

/// What an event is called, its icon and its colour.
fn face_of(what: What) -> (&'static str, &'static str, Color) {
    match what {
        What::Raid => ("raid", t!("twitch-raid"), blue()),
        What::Sub => ("star", t!("twitch-new-sub"), Color::srgb(0x8A5A00)),
        What::Gift => ("star", t!("twitch-gift"), Color::srgb(0x8A5A00)),
        What::Follow => ("heart", t!("twitch-new-follower"), Color::srgb(0xA8324A)),
        What::Bits => ("gem", t!("twitch-bits"), Color::srgb(0x0F6A8A)),
    }
}

fn about(e: &Event) -> String {
    match e.what {
        What::Raid => t!("twitch-raid-with", count = e.number),
        What::Sub if e.number > 1 => t!("twitch-subscribed-for", count = e.number),
        What::Sub => t!("twitch-subscribed").into(),
        What::Gift => t!("twitch-gave", count = e.number),
        What::Follow => t!("twitch-new-follower").into(),
        What::Bits => t!("twitch-cheered", count = e.number),
    }
}

impl View<'_> {
    pub fn stream(&self, p: &mut Pen) {
        let Some(m) = &self.t.mine else {
            self.head(p, title(self.item.kind), 0.);
            return self.wait(p, |p| {
                p.bar([4., 60., p.w * 0.3, 110.], 104.);
                p.bone([4., 190., p.w - 8., p.h - 194.], 24.)
            });
        };
        let Some(since) = m.since else {
            self.head(p, t!("twitch-not-live"), 0.);
            p.lines(
                [4., 64., p.w - 8., 44.],
                t!("twitch-not-live-help"),
                32.,
                dim(),
                3,
            );
            return;
        };
        let time = clock(now() - since);
        let followers = format!("+{}", short(m.followers));
        if p.h < 470. {
            let new = t!("twitch-plus-followers", count = m.followers);
            let w = (width(&new, 28.) + 4.).min(p.w * 0.45);
            self.live_head(p, &time, w + 12.);
            p.right([p.w - w - 4., 0., w, 48.], &new, 28., dim());
            let count = short(m.viewers);
            let size = 88.;
            let words = t!("twitch-watch-word");
            let w = width(&count, size).max(width(words, 28.)) + 8.;
            let y = 60. + ((p.h - 60. - 140.) / 2.).max(0.);
            p.fit([4., y, w, size], &count, size, ink(1.));
            p.fit([4., y + size + 8., w, 40.], words, 28., dim());
            let high = (p.h - 80.).min(150.);
            graph(p, [w + 32., p.h - high, p.w - w - 36., high - 4.], &m.trail);
            return;
        }
        let w = width(&time, 36.) + 6.;
        self.live_head(p, t!("screens-live"), w + 12.);
        p.right([p.w - w - 4., 0., w, 48.], &time, 36., ink(1.));
        let count = short(m.viewers);
        let w = width(&count, 104.) + 8.;
        p.fit([4., 60., w, 110.], &count, 104., ink(1.));
        let words = t!("twitch-watch-word");
        p.fit([w + 20., 104., p.w - w - 24., 48.], words, 32., dim());
        let mut bottom = p.h;
        if self.acts() {
            bottom -= 112.;
            let half = (p.w - 16.) / 2.;
            let clip = Button {
                glyph: "clip",
                name: t!("twitch-clip"),
                fill: blue(),
                key: "twitch-clip".into(),
            };
            let area = [0., bottom, half, 110.];
            self.button(p, area, &clip, order(json!({"op":"clip"})));
            let marker = Button {
                glyph: "marker",
                name: t!("twitch-marker"),
                fill: ink(0.32),
                key: "twitch-marker".into(),
            };
            let area = [half + 16., bottom, half, 110.];
            self.button(p, area, &marker, order(json!({"op":"marker"})));
            bottom -= 20.
        }
        if bottom - 180. >= 100. {
            bottom -= 92.;
            let w = p.w / 3.;
            for (i, (n, name)) in [
                (followers, t!("twitch-followers")),
                (short(m.subs), t!("twitch-new-subs")),
                (short(m.peak), t!("twitch-peak")),
            ]
            .into_iter()
            .enumerate()
            {
                let x = 4. + i as f32 * w;
                p.fit([x, bottom, w - 12., 50.], &n, 40., ink(1.));
                p.fit([x, bottom + 50., w - 12., 38.], name, 28., dim())
            }
            bottom -= 16.
        }
        let top = 184.;
        graph(p, [2., top, p.w - 4., bottom - top], &m.trail)
    }

    pub fn events(&self, p: &mut Pen) {
        let Some(all) = &self.t.events else {
            self.head(p, t!("twitch-happened"), 0.);
            return self.wait(p, |p| p.rows(HEAD, &ROWS));
        };
        let Some(last) = all.first() else {
            self.head(p, t!("twitch-happened"), 0.);
            let area = [4., 64., p.w - 8., 44.];
            p.lines(area, t!("twitch-nothing-yet"), 32., dim(), 3);
            return;
        };
        if p.h < 430. {
            let (glyph, name, _) = face_of(last.what);
            let age = ago(last.at);
            let w = width(&age, 28.) + 4.;
            p.symbol([4., 0.], 48., glyph, mark());
            p.fit([66., 0., p.w - w - 78., 48.], name, 32., mark());
            p.right([p.w - w - 4., 0., w, 48.], &age, 28., dim());
            let middle = 48. + (p.h - 48.) / 2.;
            p.fit([4., middle - 58., p.w - 8., 64.], &last.name, 52., ink(1.));
            let text = match last.what {
                What::Raid => t!("twitch-raid-brings", count = last.number),
                _ => about(last),
            };
            return p.fit([4., middle + 16., p.w - 8., 46.], &text, 32., dim());
        }
        self.head(p, t!("twitch-happened"), 0.);
        let pitch = 108.;
        let across = (p.w / 620.).floor().clamp(1., 3.) as usize;
        let w = (p.w - 32. * (across - 1) as f32) / across as f32;
        let down = ((p.h - HEAD) / pitch).floor() as usize;
        for (i, e) in all.iter().take(across * down).enumerate() {
            let x = (i / down) as f32 * (w + 32.);
            let y = HEAD + (i % down) as f32 * pitch;
            let (glyph, _, fill) = face_of(e.what);
            p.fill([x + 2., y + 12., 80., 80.], 24., fill);
            p.symbol([x + 20., y + 30.], 44., glyph, over(fill));
            let age = ago(e.at);
            let aw = width(&age, 28.) + 4.;
            let end = x + w - aw - 4.;
            p.right([end, y, aw, 104.], &age, 28., dim());
            let area = |dy, h| [x + 106., y + dy, end - x - 118., h];
            p.fit(area(10., 44.), &e.name, 32., ink(1.));
            p.fit(area(54., 40.), &about(e), 28., dim())
        }
    }

    pub fn ads(&self, p: &mut Pen) {
        let Some(ads) = &self.t.ads else {
            self.head(p, title(self.item.kind), 0.);
            return self.wait(p, |p| {
                p.bar([4., p.h * 0.36, p.w * 0.5, 100.], 90.);
                p.bone([4., p.h - 28., p.w - 8., 20.], 10.)
            });
        };
        if ads.unknown && ads.until.is_none_or(|at| at <= now()) {
            self.head(p, title(self.item.kind), 0.);
            let area = [4., 64., p.w - 8., 44.];
            p.lines(area, t!("twitch-ads-unknown"), 32., dim(), 3);
            return;
        }
        if let Some(until) = ads.until.filter(|at| *at > now()) {
            let amber = pen::amber();
            p.symbol([4., 2.], 44., "ad", amber);
            p.fit([62., 0., p.w - 66., 48.], t!("twitch-ads-run"), 32., amber);
            let middle = 48. + (p.h - 80.) / 2.;
            p.fit(
                [4., middle - 56., p.w - 8., 112.],
                &left(until),
                100.,
                ink(1.),
            );
            let part = 1. - (until - now()) as f32 / ads.length.max(1) as f32;
            let y = p.h - 28.;
            p.fill([4., y, p.w - 8., 20.], 10., ink(0.32));
            let done = (p.w - 8.) * part.clamp(0.03, 1.);
            return p.fill([4., y, done, 20.], 10., amber);
        }
        let next = ads.next.filter(|at| *at > now());
        let title = self.t.note.as_ref().map(|n| n.1.as_str());
        if let Some(next) = next {
            let time = left(next);
            let w = width(&time, 52.) + 8.;
            p.right([p.w - w - 4., 0., w, 64.], &time, 52., ink(1.));
            let mut x = 4.;
            if p.w - w > 260. {
                p.symbol([4., 10.], 44., "ad", dim());
                x = 62.
            }
            let text = title.unwrap_or(t!("twitch-next-ad"));
            p.fit([x, 0., p.w - w - x - 16., 64.], text, 30., dim())
        } else {
            p.symbol([4., 10.], 44., "ad", dim());
            let text = title.unwrap_or(t!("twitch-no-ad"));
            p.fit([62., 0., p.w - 66., 64.], text, 30., dim())
        }
        if !self.acts() {
            return;
        }
        let h = (p.h - 84.).clamp(TOUCH, 160.);
        let y = p.h - h;
        let later = next.is_some() && ads.snoozes > 0;
        let w = if later { (p.w - 16.) / 2. } else { p.w };
        if later {
            let snooze = Button {
                glyph: "time",
                name: t!("twitch-ad-later"),
                fill: ink(0.32),
                key: "twitch-snooze".into(),
            };
            self.button(p, [0., y, w, h], &snooze, order(json!({"op":"snooze"})))
        }
        let sure = self.t.asks("ad");
        let run = Button {
            glyph: "ad",
            name: if sure {
                t!("common-tap-again")
            } else {
                t!("twitch-ad-run")
            },
            fill: if sure { blue() } else { ink(0.32) },
            key: "twitch-ad".into(),
        };
        self.button(p, [p.w - w, y, w, h], &run, |s| {
            act(s, |hub| {
                if hub.twitch.sure("ad") {
                    hub.to_twitch(json!({"op":"ad","seconds":AD}))
                }
            })
        })
    }
}
