//! The busiest program, or one that was picked.
use super::*;

impl View<'_> {
    pub fn busiest(&self, p: &mut Pen) {
        let lanes: Vec<usize> = kinds().filter(|k| *k != DISK).collect();
        let on = number(self.s, self.id).min(lanes.len() - 1);
        let what = lanes[on];
        let app = ranked(&self.look.apps, what)[0];
        let w = p.w - 40.;
        p.text([20., 10., w, 32.], t!("widgets-busiest"), 21., ink(0.84));
        p.icon([20., 48.], 60., app);
        p.lines([92., 48., w - 72., 60.], &app.name, 29., ink(1.), 2);
        let foot = p.h - TOUCH - 14.;
        let size = ((foot - 116. - 34.) * 0.86).min(w * 0.36).max(40.);
        let text = amount(what, app.uses[what]);
        let size = size * (w / width(&text, size)).min(1.);
        let number = updates::value(self.s, self.id, 0, text, size * p.u, ink(1.));
        let tall = foot - 116. - 34.;
        p.add(
            p.area(20., 112., w, tall)
                .child(row().size(w * p.u, tall * p.u).center_y().child(number)),
        );
        let words = [
            t!("tasks-of-processor"),
            t!("tasks-of-graphics"),
            t!("tasks-of-memory"),
        ][what];
        p.fit([20., foot - 38., w, 28.], words, 21., ink(0.84));
        let gap = 8.;
        let wide = (w - gap * (lanes.len() - 1) as f32) / lanes.len() as f32;
        for (i, &lane) in lanes.iter().enumerate() {
            let (fill, c) = if i == on {
                (warm(self.s), over(warm(self.s)))
            } else {
                (ink(0.27), ink(1.))
            };
            let face = p.button(
                [20. + i as f32 * (wide + gap), foot, wide, TOUCH],
                title(lane),
                fill,
                c,
            );
            let id = self.id;
            p.add(self.tap(face, p, format!("tasks-lane-{i}-{id}"), move |s| {
                set_number(s, id, i)
            }))
        }
    }

    pub fn one(&self, p: &mut Pen) {
        let saved = self.s.work.config(self.id).map_or_default(|c| c.0);
        let (key, name) = saved.split_once('\n').unwrap_or_default();
        let picked = choice(self.id);
        let staged = !self.touch && key.is_empty();
        if (key.is_empty() || picked.choosing) && !staged {
            return self.pick(p, picked.page, !key.is_empty());
        }
        let app = if staged {
            Some(ranked(&self.look.apps, CPU)[0])
        } else {
            self.find(Some(key))
        };
        let w = p.w - 40.;
        let mut head = Pen::part(p, w, 76.);
        if let Some(app) = app {
            head.icon([0., 10.], 56., app);
            head.fit([68., 8., w - 68. - 30., 34.], &app.name, 28., ink(1.));
            head.mark([68., 48.], 18., app.state);
            let c = if app.state == State::Hung {
                amber()
            } else {
                ink(0.86)
            };
            head.fit([94., 42., w - 100., 30.], state_name(app.state), 20., c)
        } else {
            head.fit([0., 8., w - 30., 34.], name, 28., ink(1.));
            head.fit(
                [0., 42., w - 30., 30.],
                t!("tasks-not-open"),
                20.,
                ink(0.86),
            )
        }
        if self.touch {
            head.symbol([w - 24., 26.], 22., "right", ink(0.8))
        }
        let id = self.id;
        let face = head
            .done()
            .absolute(20. * p.u, 6. * p.u)
            .label(t!("tasks-choose-another"));
        p.add(self.tap(face, p, format!("tasks-other-{id}"), move |_| {
            choose(id, |c| (c.choosing, c.page) = (true, 0))
        }));
        let Some(app) = app else {
            let y = p.h / 2.;
            p.lines(
                [20., y - 20., w, 30.],
                t!("tasks-not-open-help"),
                22.,
                ink(0.86),
                3,
            );
            return;
        };
        let lanes: Vec<usize> = kinds().filter(|k| *k != DISK).collect();
        let line = (p.h - 96.) / lanes.len() as f32;
        let colors = [warm(self.s), second(self.s), ink(0.75)];
        for (i, what) in lanes.into_iter().enumerate() {
            let y = 86. + i as f32 * line;
            p.text([20., y, w / 2., 30.], title(what), 22., ink(0.84));
            self.value(
                p,
                format!("one-{what}"),
                [20. + w / 2., y, w / 2., 30.],
                &amount(what, app.uses[what]),
                25.,
                ink(1.),
                Side::Right,
            );
            let h = line - 40.;
            if h < 12. {
                continue;
            }
            let values = app.past.iter().map(|u| u[what]);
            let most = values.clone().fold(0., f32::max);
            // Memory is measured against what it was, or its line would always lie flat.
            let top = [10_f32, 10., 0.2][what].max(most * 1.15);
            let line = glide::Line {
                values: values.collect(),
                color: colors[what.min(2)],
            };
            let name = self.part(format!("one-{}-{what}", app.key));
            let size = [w * p.u, h * p.u];
            p.add(
                glide::lines(&name, self.look(), vec![line], top, size, 3.5 * p.u)
                    .absolute(20. * p.u, (y + 32.) * p.u),
            )
        }
    }

    pub fn pick(&self, p: &mut Pen, page: usize, back: bool) {
        let id = self.id;
        let w = p.w - 40.;
        let mut x = 20.;
        if back {
            let face = p
                .area(12., 3., TOUCH, TOUCH)
                .center()
                .child(icons::symbol("left", 28. * p.u, ink(1.)))
                .label(t!("tasks-keep"));
            p.add(self.tap(face, p, format!("tasks-keep-{id}"), move |_| {
                choose(id, |c| c.choosing = false)
            }));
            x += 62.
        }
        p.fit([x, 6., p.w - x - 20., 62.], t!("tasks-which"), 27., ink(1.));
        let mut apps: Vec<&App> = self.look.apps.iter().collect();
        apps.sort_by_key(|a| (a.state == State::Background, a.name.to_lowercase()));
        let across = (w / 150.).floor().max(2.) as usize;
        let wide = w / across as f32;
        let mut room = p.h - 78.;
        let line = 96.;
        let mut down = (room / line).floor().max(1.) as usize;
        let pages = if apps.len() > across * down {
            room -= 62.;
            down = (room / line).floor().max(1.) as usize;
            apps.len().div_ceil(across * down)
        } else {
            1
        };
        let page = page.min(pages - 1);
        let line = room / down as f32;
        for (i, app) in apps
            .iter()
            .skip(page * across * down)
            .take(across * down)
            .enumerate()
        {
            let (c, r) = ((i % across) as f32, (i / across) as f32);
            let mut face = Pen::part(p, wide - 6., line - 6.);
            let d = (line - 48.).clamp(36., 60.);
            face.icon([(wide - 6. - d) / 2., 4.], d, app);
            face.middle(
                [2., d + 6., wide - 10., line - 14. - d],
                &app.name,
                21.,
                ink(1.),
            );
            let face = face
                .done()
                .absolute((20. + c * wide) * p.u, (72. + r * line) * p.u)
                .label(app.name.clone());
            let saved = format!("{}\n{}", app.key, app.name);
            p.add(self.tap(face, p, format!("tasks-pick-{i}-{id}"), move |s| {
                s.work.set(id, saved.clone(), 0);
                s.work.save();
                choose(id, |c| (c.choosing, c.page) = (false, 0))
            }))
        }
        if pages > 1 {
            self.pager(p, (p.w - 238.) / 2., p.h - 62., page, pages)
        }
    }

    pub fn help(&self, p: &mut Pen) {
        let w = p.w - 40.;
        let mut waiting = WAITING.lock().unwrap().clone();
        waiting.retain(|(key, since)| {
            since.elapsed() < PATIENCE
                && self.find(Some(key)).is_some_and(|a| a.state == State::Hung)
        });
        let mut stuck: Vec<&App> = self
            .look
            .apps
            .iter()
            .filter(|a| a.state == State::Hung)
            .collect();
        stuck.sort_by_key(|a| a.hung);
        let asks = stuck
            .iter()
            .find(|a| !waiting.iter().any(|(key, _)| *key == a.key));
        let Some(app) = asks else {
            return self.calm(p, stuck.first().copied());
        };
        p.icon([20., 18.], 66., app);
        p.mark([68., 60.], 32., State::Hung);
        let top = 96.;
        let used = p.lines([20., top, w, 38.], &app.name, 31., ink(1.), 2);
        p.fit(
            [20., top + used, w, 34.],
            t!("tasks-is-stuck"),
            26.,
            amber(),
        );
        let since = app.hung.map_or(0, |t| t.elapsed().as_secs());
        let foot = p.h - TOUCH - 16.;
        let note = choice(self.id).note.filter(|n| n.0.elapsed() < NOTE);
        let more = stuck.len() - 1;
        let words = if let Some((_, note)) = note {
            vec![note]
        } else {
            let mut words = vec![t!("tasks-for", time = moment(since))];
            if more > 0 {
                words.push(t!("tasks-more-stuck", more = more))
            }
            words.push(t!("tasks-unsaved").into());
            words
        };
        let mut y = top + used + 42.;
        for text in words {
            if y + 28. > foot {
                break;
            }
            p.fit([20., y, w, 28.], &text, 21., ink(0.86));
            y += 29.
        }
        if !self.touch_room(app) {
            return;
        }
        let wide = (w - 12.) / 2.;
        let face = p.button(
            [20., foot, wide, TOUCH],
            t!("folder-wait"),
            ink(0.27),
            ink(1.),
        );
        let key = app.key.clone();
        p.add(
            self.tap(face, p, format!("tasks-wait-{}", self.id), move |_| {
                let mut all = WAITING.lock().unwrap();
                all.retain(|w| w.0 != key);
                all.push((key.clone(), Instant::now()))
            }),
        );
        let fill = amber();
        let face = p.button(
            [32. + wide, foot, wide, TOUCH],
            t!("tasks-hold-to-close"),
            fill,
            readable(fill),
        );
        p.add(self.closing(face, p, app))
    }

    pub fn calm(&self, p: &mut Pen, waiting: Option<&App>) {
        let w = p.w - 40.;
        let (title, text) = if !reader::hangs() {
            (
                t!("tasks-not-known").to_string(),
                t!("tasks-not-known-help").into(),
            )
        } else if let Some(app) = waiting {
            (
                t!("tasks-waiting-for", name = app.name),
                t!("tasks-more-time").into(),
            )
        } else {
            let n = self.look.apps.len();
            (
                t!("tasks-all-respond").to_string(),
                t!("tasks-count-open", count = n),
            )
        };
        let d = (p.h * 0.3).min(120.);
        let mut y = p.h * 0.5 - d;
        let middle = p.w / 2.;
        if waiting.is_none() && reader::hangs() {
            let tick = flair::tick(
                &format!("tasks-calm-{}", self.id),
                true,
                d * p.u,
                ink(0.4),
                warm(self.s),
            );
            p.add(tick.absolute((middle - d / 2.) * p.u, y * p.u))
        } else if let Some(app) = waiting {
            p.icon([middle - d / 2., y], d, app)
        } else {
            p.mark([middle - d / 2., y], d, State::Background)
        }
        y += d + 14.;
        for (text, size, c) in [(title, 28., ink(1.)), (text, 21., ink(0.86))] {
            for line in wrap(&text, size, w, 3) {
                p.middle([20., y, w, size * 1.3], &line, size, c);
                y += size * 1.3
            }
            y += 4.
        }
    }
}
