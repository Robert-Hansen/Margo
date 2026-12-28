//! One program beside the list.
use super::*;

impl View<'_> {
    pub fn details(&self, p: &mut Pen) {
        let picked = choice(self.id);
        let app = self
            .find(picked.app.as_deref())
            .unwrap_or_else(|| ranked(&self.look.apps, CPU)[0]);
        self.side_by_side(p, app, false)
    }

    pub fn side_by_side(&self, p: &mut Pen, app: &App, back: bool) {
        // Where it is narrow the app goes below the list.
        let below = p.w < 800. && p.h > 560.;
        let left = if below {
            p.w - 8.
        } else {
            (p.w * 0.29).clamp(310., 430.)
        };
        let high = if below {
            let all = 24. + TOUCH * self.look.apps.len() as f32;
            all.min(p.h * 0.5)
        } else {
            p.h
        };
        let apps = ranked(&self.look.apps, CPU);
        let top = if back { 78. } else { 12. };
        if back {
            p.add(self.back(p, 14., 10.))
        }
        let mut room = high - top - 12.;
        let line = TOUCH;
        let mut rows = (room / line).floor().max(1.) as usize;
        let pages = if apps.len() > rows {
            room -= 62.;
            rows = (room / line).floor().max(1.) as usize;
            apps.len().div_ceil(rows)
        } else {
            1
        };
        let page = choice(self.id).page.min(pages - 1);
        let shown = || apps.iter().skip(page * rows).take(rows);
        if let Some(r) = shown().position(|a| a.key == app.key) {
            let [x, y, w, h] = [14., top + r as f32 * line, left - 20., line - 2.];
            let bar = p.area(x, y, w, h).radius(16. * p.u).fill(ink(0.3));
            let to = [x, y, w, h].map(|v| v * p.u);
            p.add(glide::place(bar, &self.part("picked"), to, None))
        }
        for (r, a) in shown().enumerate() {
            let y = top + r as f32 * line;
            let mut face = Pen::part(p, left - 20., line - 2.);
            let tall = line - 2.;
            face.icon([12., (tall - 40.) / 2.], 40., a);
            let marked = a.state != State::Running;
            let end = left - 20. - 84.;
            let space = end - 64. - if marked { 32. } else { 4. };
            face.fit([64., 0., space, tall], &a.name, 25., ink(1.));
            if marked {
                face.mark([end - 26., tall / 2. - 10.], 20., a.state)
            }
            self.value(
                &mut face,
                format!("side-{}", a.key),
                [end, 0., 70., tall],
                &amount(CPU, a.uses[CPU]),
                25.,
                ink(1.),
                Side::Right,
            );
            let face = self
                .moved(p, face, &a.key, [14., y, left - 20., tall])
                .label(Self::words(a));
            let (id, key) = (self.id, a.key.clone());
            let name = format!("tasks-row-{key}-{id}");
            p.add(self.tap(face, p, name, move |_| {
                let key = key.clone();
                choose(id, |c| {
                    c.app = Some(key);
                    c.note = None
                })
            }))
        }
        if pages > 1 {
            self.pager(p, 14., high - 64., page, pages)
        }
        if below {
            p.fill([14., high + 6., p.w - 28., 2.], 1., ink(0.3));
            let area = [14., high + 20., p.w - 28., p.h - high - 20.];
            return self.panel(p, area, app, false);
        }
        p.fill([left + 6., 16., 2., p.h - 32.], 1., ink(0.3));
        self.panel(p, [left + 28., 0., p.w - left - 52., p.h], app, false)
    }

    pub fn back(&self, p: &Pen, x: f32, y: f32) -> El {
        let id = self.id;
        let face = p
            .area(x, y - 3., 190., TOUCH)
            .radius(16. * p.u)
            .fill(ink(0.25))
            .center()
            .child(
                row()
                    .center_y()
                    .gap(10. * p.u)
                    .child(icons::symbol("left", 24. * p.u, ink(1.)))
                    .child(label(t!("tasks-all"), 24. * p.u, ink(1.))),
            )
            .label(t!("tasks-back"));
        self.tap(face, p, format!("tasks-back-{id}"), move |_| {
            choose(id, |c| (c.app, c.note) = (None, None))
        })
    }

    /// Everything about one app, and what can be done with it.
    pub fn panel(&self, p: &mut Pen, [x, y, w, h]: [f32; 4], app: &App, back: bool) {
        let mut left = x;
        if back {
            p.add(self.back(p, x, y + 14.));
            left += 210.
        }
        let stats: Vec<usize> = if w - (left - x) > 640. {
            vec![MEMORY, DISK]
        } else if w - (left - x) > 470. {
            vec![MEMORY]
        } else {
            vec![]
        };
        let wide = 150.;
        let edge = x + w - stats.len() as f32 * wide;
        p.icon([left, y + 16.], 56., app);
        let space = edge - left - 80.;
        p.fit([left + 70., y + 12., space, 36.], &app.name, 32., ink(1.));
        let note = choice(self.id).note.filter(|n| n.0.elapsed() < NOTE);
        if let Some((_, note)) = note {
            p.fit([left + 70., y + 48., space, 28.], &note, 21., amber())
        } else {
            p.mark([left + 70., y + 53.], 18., app.state);
            let text = match app.state {
                State::Running => t!("tasks-running-for", time = time(app.open)),
                State::Hung => {
                    let since = app.hung.map_or(0, |t| t.elapsed().as_secs());
                    t!("tasks-stuck-for", time = moment(since))
                }
                other => t!(
                    "tasks-state-open-for",
                    state = state_name(other),
                    time = time(app.open)
                ),
            };
            let c = if app.state == State::Hung {
                amber()
            } else {
                ink(0.86)
            };
            p.fit([left + 96., y + 48., space - 26., 28.], &text, 21., c)
        }
        for (i, &what) in stats.iter().enumerate() {
            let x = edge + i as f32 * wide;
            p.text([x, y + 12., wide, 28.], title(what), 21., ink(0.84));
            self.value(
                p,
                format!("panel-{}-{what}", app.key),
                [x, y + 40., wide - 8., 36.],
                &amount(what, app.uses[what]),
                28.,
                ink(1.),
                Side::Left,
            )
        }
        let actions = self.touch_room(app);
        let foot = if actions { TOUCH + 14. } else { 0. };
        self.graph(p, [x, y + 90., w, h - 90. - foot - 14.], app);
        if actions {
            self.actions(p, [x, y + h - TOUCH - 14., w, TOUCH], app)
        }
    }

    /// Whether there is anything to do with this app. Margo leaves itself alone.
    pub fn touch_room(&self, app: &App) -> bool {
        !app.mine && !self.s.access.viewer
    }

    pub fn graph(&self, p: &mut Pen, [x, y, w, h]: [f32; 4], app: &App) {
        if h < 40. {
            return;
        }
        let lanes: Vec<(usize, Color)> = [(GPU, second(self.s)), (CPU, warm(self.s))]
            .into_iter()
            .filter(|l| l.0 != GPU || reader::graphics())
            .collect();
        let most = app.past.iter().flat_map(|u| [u[CPU], u[GPU]]);
        let most = most.fold(0., f32::max);
        // The scale grows in steps, so that it does not wobble.
        let top = [10., 25., 50., 100.]
            .into_iter()
            .find(|t| most <= *t)
            .unwrap_or(100.);
        let words = h > 120.;
        let (side, under) = (138., if words { 28. } else { 0. });
        let (gw, gh) = (w - side, h - under);
        for part in [0., 0.5, 1.] {
            p.fill([x, y + part * (gh - 2.), gw, 2.], 0., ink(0.28))
        }
        let drawn = lanes
            .iter()
            .map(|&(what, color)| glide::Line {
                values: app.past.iter().map(|u| u[what]).collect(),
                color,
            })
            .collect();
        let name = self.part(format!("graph-{}", app.key));
        let size = [gw * p.u, gh * p.u];
        p.add(
            glide::lines(&name, self.look(), drawn, top, size, 4.5 * p.u)
                .absolute(x * p.u, y * p.u),
        );
        let tall = (gh / lanes.len() as f32).min(40.);
        for (i, &(what, c)) in lanes.iter().enumerate() {
            let y = y + i as f32 * tall;
            p.fill([x + gw + 14., y + tall / 2. - 6., 12., 12.], 6., c);
            let text = format!("{} {}", title(what), amount(what, app.uses[what]));
            let name = format!("lane-{}-{what}", app.key);
            let area = [x + gw + 33., y, side - 33., tall];
            self.value(p, name, area, &text, 23., ink(1.), Side::Left)
        }
        if words {
            let size = 19.;
            p.text(
                [x, y + gh + 2., 200., 26.],
                t!("tasks-minute-ago"),
                size,
                ink(0.8),
            );
            p.right(
                [x + gw - 100., y + gh + 2., 100., 26.],
                t!("common-now"),
                size,
                ink(0.8),
            );
            let text = t!("tasks-top-line", top = format!("{top}"));
            p.middle(
                [x + 200., y + gh + 2., gw - 300., 26.],
                &text,
                size,
                ink(0.8),
            )
        }
    }

    pub fn actions(&self, p: &mut Pen, [x, y, w, h]: [f32; 4], app: &App) {
        let id = self.id;
        let front = reader::fronts(app) && app.state != State::Background;
        let count = 1. + f32::from(u8::from(front)) + f32::from(u8::from(reader::gentles(app)));
        let gap = 14.;
        let wide = ((w - gap * (count - 1.)) / count).min(420.);
        let mut x = x;
        if front {
            let fill = warm(self.s);
            let face = p.button([x, y, wide, h], t!("tasks-to-front"), fill, over(fill));
            let app = app.clone();
            let name = format!("tasks-front-{}-{id}", app.key);
            p.add(self.tap(face, p, name, move |_| {
                if !reader::front(&app) {
                    refuse(id)
                }
            }));
            x += wide + gap
        }
        if reader::gentles(app) {
            let on = !app.gentle;
            let text = if on {
                t!("tasks-less-power")
            } else {
                t!("tasks-full-power")
            };
            let face = p.button([x, y, wide, h], text, ink(0.27), ink(1.));
            let app = app.clone();
            let name = format!("tasks-gentle-{}-{id}", app.key);
            p.add(self.tap(face, p, name, move |_| {
                if reader::gentle(&app, on) {
                    let text = if on {
                        t!("tasks-others-first")
                    } else {
                        t!("tasks-has-full-power")
                    };
                    tell(id, text)
                } else {
                    refuse(id)
                }
            }));
            x += wide + gap
        }
        let face = p.button(
            [x, y, wide, h],
            t!("tasks-hold-to-close"),
            ink(0.27),
            ink(1.),
        );
        p.add(self.closing(face, p, app))
    }

    /// A button that closes the app after it was held. Its key names the app, so that holding it
    /// does nothing when another app takes its place meanwhile.
    pub fn closing(&self, face: El, p: &Pen, app: &App) -> El {
        if !self.touch {
            return face;
        }
        let (id, app) = (self.id, app.clone());
        let hint = move |_: &mut Deck| tell(id, t!("tasks-keep-holding"));
        flair::hold(
            gesture(face, p.u, hint),
            &format!("tasks-close-{}-{id}", app.key),
            16. * p.u,
            move |s| {
                access::audit(s, "app.close", &app.name);
                if reader::close(&app) {
                    tell(id, t!("tasks-asked"))
                } else {
                    refuse(id)
                }
            },
        )
    }
}
