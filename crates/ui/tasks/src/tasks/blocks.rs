//! Areas as large as what a program uses.
use super::*;

impl View<'_> {
    pub fn blocks(&self, p: &mut Pen) {
        let beside = p.w > 1080.;
        let side = if beside {
            (p.w * 0.28).clamp(330., 440.)
        } else {
            0.
        };
        let foot = if beside { 0. } else { 76. };
        let area = [20., 16., p.w - 40. - side, p.h - 32. - foot];
        let mut apps = ranked(&self.look.apps, MEMORY);
        // Blocks that are too small to read are put together.
        let per = area[2] * area[3] / self.look.all[MEMORY].max(0.1);
        let small = apps
            .iter()
            .position(|a| a.calm[MEMORY] * per < 13_000.)
            .unwrap_or(apps.len());
        let others: f32 = apps[small..].iter().map(|a| a.calm[MEMORY]).sum();
        let many = apps.len() - small;
        apps.truncate(small);
        let rest = self.look.rest[MEMORY].max(0.);
        let mut sizes: Vec<(f32, Option<&App>, String)> = apps
            .iter()
            .map(|a| (a.calm[MEMORY], Some(*a), a.name.clone()))
            .collect();
        if others * per > 6000. {
            let name = t!("tasks-others", many = many);
            sizes.push((others, None, name))
        }
        let system = if cfg!(windows) {
            t!("tasks-rest-windows")
        } else {
            t!("tasks-rest-system")
        };
        sizes.push((rest.max(0.05), None, system.into()));
        sizes.sort_by(|a, b| b.0.total_cmp(&a.0));
        let picked = choice(self.id).app;
        let chosen = self.find(picked.as_deref()).or(apps.first().copied());
        let weights: Vec<f32> = sizes.iter().map(|s| s.0).collect();
        for (i, ([x, y, w, h], (memory, app, name))) in
            tiles(area, &weights).into_iter().zip(&sizes).enumerate()
        {
            let (w, h) = (w - 5., h - 5.);
            if w < 4. || h < 4. {
                continue;
            }
            let mut face = Pen::part(p, w, h);
            let own = app.map_or_else(|| if i == 0 { "0" } else { "other" }, |a| &a.key);
            let own = format!("block-{own}-{}", app.is_none() && name == system);
            let fill = match app {
                Some(a) => heat(self.s, a.uses[CPU] / 50.),
                None => ink(0.23),
            };
            let on = app.is_some_and(|a| chosen.is_some_and(|c| c.key == a.key));
            let size = (w * 0.14).min(h * 0.24).clamp(20., 28.);
            let pad = if w < 130. { 9. } else { 14. };
            let value = amount(MEMORY, *memory);
            let hung = app.is_some_and(|a| a.state == State::Hung);
            let both = h > size * 2.9 + 12.;
            let lines = if both && h > size * 4.4 { 2 } else { 1 };
            let used = face.lines(
                [
                    pad,
                    10.,
                    w - 2. * pad - if hung { 32. } else { 0. },
                    size * 1.25,
                ],
                name,
                size,
                ink(1.),
                lines,
            );
            if both {
                let big = (size * 1.35).min(w * 0.2).max(20.);
                let area = [pad, 12. + used, w - 2. * pad, big * 1.25];
                self.value(&mut face, &own, area, &value, big, ink(1.), Side::Left)
            }
            if hung {
                face.mark([w - pad - 24., 12.], 24., State::Hung)
            }
            let mut face = self
                .moved(p, face, &own, [x, y, w, h])
                .radius(14. * p.u)
                .label(format!("{name}, {value}"));
            face = glide::fill(face, &self.part(&own), fill);
            if on {
                face = face.border(4. * p.u, ink(1.))
            }
            let id = self.id;
            p.add(match app {
                Some(a) => {
                    let key = a.key.clone();
                    self.tap(face, p, format!("tasks-block-{key}-{id}"), move |_| {
                        let key = key.clone();
                        choose(id, |c| c.app = Some(key))
                    })
                }
                None => face.key(own),
            })
        }
        let Some(app) = chosen else { return };
        if !beside {
            let y = p.h - 78.;
            p.icon([24., y + 8.], 48., app);
            let values: Vec<usize> = kinds()
                .filter(|k| *k != DISK || p.w > 900.)
                .filter(|k| *k != MEMORY)
                .collect();
            let wide = 124.;
            let end = p.w - 24. - values.len() as f32 * wide;
            p.fit([86., y, end - 100., 64.], &app.name, 28., ink(1.));
            for (i, what) in values.into_iter().enumerate() {
                let x = end + i as f32 * wide;
                p.text([x, y + 4., wide, 26.], title(what), 20., ink(0.84));
                self.value(
                    p,
                    format!("chosen-{what}"),
                    [x, y + 30., wide - 8., 32.],
                    &amount(what, app.uses[what]),
                    26.,
                    ink(1.),
                    Side::Left,
                )
            }
            return;
        }
        let (x, w) = (p.w - side, side - 24.);
        p.icon([x, 20.], 60., app);
        p.fit([x + 74., 18., w - 74., 36.], &app.name, 30., ink(1.));
        let text = match app.state {
            State::Hung => t!("widgets-stuck").into(),
            _ => t!("tasks-open-for", time = time(app.open)),
        };
        let c = if app.state == State::Hung {
            amber()
        } else {
            ink(0.86)
        };
        p.fit([x + 74., 54., w - 74., 28.], &text, 21., c);
        let legend = if p.h > 420. { 70. } else { 0. };
        let lines: Vec<usize> = kinds().collect();
        let line = ((p.h - 96. - legend - 16.) / lines.len() as f32).min(64.);
        for (i, what) in lines.into_iter().enumerate() {
            let y = 96. + i as f32 * line;
            p.fill([x, y, w, 2.], 0., ink(0.28));
            p.text([x, y, w / 2., line], title(what), 24., ink(0.84));
            self.value(
                p,
                format!("chosen-{what}"),
                [x + w / 2., y, w / 2., line],
                &amount(what, app.uses[what]),
                26.,
                ink(1.),
                Side::Right,
            )
        }
        if legend > 0. {
            for (i, text) in [t!("tasks-legend-size"), t!("tasks-legend-color")]
                .into_iter()
                .enumerate()
            {
                let y = p.h - 78. + i as f32 * 30.;
                p.fit([x, y, w, 28.], text, 21., ink(0.84))
            }
        }
    }
}
