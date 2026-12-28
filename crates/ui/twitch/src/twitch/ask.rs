//! Polls and predictions: how one goes, or the questions that wait to be asked.
use super::parts::*;
use super::*;

const BUTTON: f32 = 92.;

fn percent(all: &[Choice], c: &Choice) -> String {
    format!("{:.0}%", share(all, c.count) * 100.)
}

/// One answer, filled as far as its part of all.
fn bar(p: &Pen, w: f32, h: f32, all: &[Choice], c: &Choice, fill: Color) -> El {
    let mut bar = Pen::part(p, w, h);
    let part = percent(all, c);
    let end = width(&part, 32.) + 4.;
    let color = over(fill);
    bar.add(
        bar.area(0., 0., w, h)
            .clip_rounded(28.0_f32.min(h / 2.) * p.u)
            .fill(ink(0.27))
            .child(bar.area(0., 0., w * share(all, c.count), h).fill(fill)),
    );
    // The text lies on both colours, so the lighter part has to stay dark enough for it.
    let text = if themes::contrast(color, pen::solid(ink(0.27))) > 4. {
        color
    } else {
        ink(1.)
    };
    let side = pen::Side::Left;
    bar.sized([28., 0., w - end - 68., h], &c.title, 32., text, side);
    bar.sized(
        [w - end - 28., 0., end, h],
        &part,
        32.,
        text,
        pen::Side::Right,
    );
    bar.done().label(format!("{}, {part}", c.title))
}

impl View<'_> {
    pub fn ask(&self, p: &mut Pen) {
        if let Some(poll) = &self.t.poll {
            self.poll(p, poll)
        } else if let Some(prediction) = &self.t.prediction {
            self.prediction(p, prediction)
        } else {
            self.questions(p)
        }
    }

    /// The first two lines: what it is, how long it still goes on, and the question.
    fn asked(&self, p: &mut Pen, what: &str, time: &str, question: &str) -> f32 {
        let w = width(time, 34.) + 6.;
        let text = self.t.note.as_ref().map_or(what, |n| &n.1);
        p.fit([4., 0., p.w - w - 20., 48.], text, 30., mark());
        p.right([p.w - w - 4., 0., w, 48.], time, 34., ink(1.));
        64. + p.lines([4., 60., p.w - 8., 56.], question, 40., ink(1.), 2) + 16.
    }

    fn bars(p: &mut Pen, [top, bottom]: [f32; 2], all: &[Choice]) {
        let n = all.len().max(1) as f32;
        let gap = 14.;
        let h = ((bottom - top - gap * (n - 1.)) / n).min(100.);
        let most = all.iter().map(|c| c.count).max().unwrap_or(0);
        for (i, c) in all.iter().enumerate() {
            let y = top + i as f32 * (h + gap);
            let leads = c.count == most && most > 0;
            let fill = if leads { blue() } else { ink(0.42) };
            let bar = bar(p, p.w, h, all, c, fill);
            p.add(el().absolute(0., y * p.u).child(bar))
        }
    }

    fn poll(&self, p: &mut Pen, poll: &Poll) {
        let time = if poll.done {
            t!("twitch-result").into()
        } else {
            left(poll.until)
        };
        let top = self.asked(p, t!("twitch-poll"), &time, &poll.title);
        let bottom = p.h - BUTTON - 8.;
        Self::bars(p, [top, bottom - 8.], &poll.choices);
        let votes = t!("twitch-votes", count = poll.votes());
        if poll.done || !self.acts() {
            return p.fit([4., bottom + 4., p.w - 8., BUTTON], &votes, 30., dim());
        }
        let sure = self.t.asks("poll");
        let end = Button {
            glyph: "",
            name: if sure {
                t!("common-tap-again")
            } else {
                t!("twitch-end-now")
            },
            fill: if sure { blue() } else { ink(0.32) },
            key: "twitch-end".into(),
        };
        let w = (width(end.name, 30.) + 56.).min(p.w * 0.55);
        p.fit([4., bottom + 4., p.w - w - 20., BUTTON], &votes, 30., dim());
        self.button(p, [p.w - w, bottom + 4., w, BUTTON], &end, |s| {
            act(s, |hub| {
                if hub.twitch.sure("poll") {
                    hub.to_twitch(json!({"op":"end-poll"}))
                }
            })
        })
    }

    fn prediction(&self, p: &mut Pen, m: &Prediction) {
        let closed = m.closed();
        let time = match (&m.right, closed) {
            (Some(_), _) => t!("twitch-result").into(),
            (_, true) => t!("twitch-closed").into(),
            _ => left(m.until),
        };
        let top = self.asked(p, t!("twitch-prediction"), &time, &m.title);
        let bottom = p.h - BUTTON - 8.;
        let hint = match &m.right {
            Some(id) => match m.choices.iter().find(|c| c.id == *id) {
                Some(c) => t!("twitch-was-right", name = c.title.as_str()),
                None => t!("twitch-refunded").into(),
            },
            None if closed => t!("twitch-who-was-right").into(),
            None => String::new(),
        };
        let end = if hint.is_empty() {
            bottom
        } else {
            bottom - 48.
        };
        if let [a, b] = &m.choices[..] {
            let (gap, h) = (16., (end - top - 12.).min(170.));
            let w = (p.w - gap) / 2.;
            let sides = [(a, 0x1D5FA8), (b, 0x96307A)];
            for (i, (c, fill)) in sides.into_iter().enumerate() {
                let x = i as f32 * (w + gap);
                p.fill([x, top, w, h], 32., Color::srgb(fill));
                let line = |y: f32, high: f32| [x + 26., top + h * y, w - 44., h * high];
                let side = pen::Side::Left;
                p.sized(line(0.08, 0.26), &c.title, 32., white(), side);
                let part = percent(&m.choices, c);
                p.sized(line(0.34, 0.36), &part, 60_f32.min(h * 0.36), white(), side);
                let points = t!("twitch-points", count = short(c.count));
                p.sized(line(0.7, 0.22), &points, 28., white(), side)
            }
        } else {
            Self::bars(p, [top, end - 12.], &m.choices)
        }
        if !hint.is_empty() {
            p.fit([4., bottom - 46., p.w - 8., 40.], &hint, 28., dim())
        }
        if m.right.is_some() || !self.acts() {
            return;
        }
        // Whoever was right, and the way out. Before that nobody can be right yet.
        let refund = ("refund".to_owned(), t!("twitch-refund").to_owned());
        let mut buttons: Vec<(String, String)> = if closed {
            let all = m.choices.iter();
            all.map(|c| (c.id.clone(), c.title.clone())).collect()
        } else {
            vec![("lock".into(), t!("twitch-close-now").into())]
        };
        buttons.push(refund);
        let n = buttons.len() as f32;
        let w = (p.w - 12. * (n - 1.)) / n;
        for (i, (id, name)) in buttons.into_iter().enumerate() {
            let sure = self.t.asks(&id);
            let b = Button {
                glyph: "",
                name: if sure { t!("common-tap-again") } else { &name },
                fill: if sure { blue() } else { ink(0.32) },
                key: format!("twitch-right-{id}"),
            };
            let area = [i as f32 * (w + 12.), bottom + 4., w, BUTTON];
            self.button(p, area, &b, move |s| {
                act(s, |hub| {
                    if hub.twitch.sure(&id) {
                        hub.to_twitch(match id.as_str() {
                            "lock" | "refund" => json!({"op":id}),
                            _ => json!({"op":"resolve","choice":id}),
                        })
                    }
                })
            })
        }
    }

    /// Nothing runs, so one can be started.
    fn questions(&self, p: &mut Pen) {
        self.head(p, t!("twitch-ask-chat"), 0.);
        let all = questions(&self.login());
        let (h, gap) = (136., 14.);
        let across = (p.w / 700.).floor().clamp(1., 2.) as usize;
        let w = (p.w - gap * (across - 1) as f32) / across as f32;
        let mut parts = Vec::new();
        for (i, q) in all.iter().enumerate() {
            let mut face = Pen::part(p, w, h);
            face.fill([0., 0., w, h], 28., ink(0.3));
            let area = |y, h| [28., y, w - 56., h];
            face.fit(area(22., 48.), &q.title, 32., ink(1.));
            face.fit(area(72., 40.), &kind(q), 28., dim());
            let ask = json!({"op":if q.predict {"predict"} else {"poll"},
                "title":q.title,"answers":q.answers,"seconds":q.seconds});
            let key = format!("twitch-question-{i}");
            let face = face.done().radius(28. * p.u);
            let face = self.touch(p, face, &q.title, &key, order(ask));
            let x = (i % across) as f32 * (w + gap);
            let y = (i / across) as f32 * (h + gap);
            parts.push(el().absolute(x * p.u, y * p.u).child(face))
        }
        let whole = all.len().div_ceil(across) as f32 * (h + gap) - gap;
        let area = [HEAD, p.h - HEAD - 54.];
        self.list(p, "twitch-questions", area, whole.max(0.), parts);
        let help = t!("twitch-ask-own");
        p.fit([4., p.h - 46., p.w - 8., 42.], help, 28., dim())
    }
}

/// What a question becomes, and for how long.
pub fn kind(q: &Question) -> String {
    let minutes = t!("common-minutes-short", count = q.seconds.div_ceil(60));
    let what = if q.predict {
        t!("twitch-prediction")
    } else {
        t!("twitch-poll")
    };
    format!("{what}, {minutes}")
}
