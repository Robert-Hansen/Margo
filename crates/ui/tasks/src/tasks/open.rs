//! The open programs as icons.
use super::*;

impl View<'_> {
    pub fn icons(&self, p: &mut Pen) {
        let w = p.w - 36.;
        let mut apps: Vec<&App> = self.look.apps.iter().collect();
        apps.sort_by_key(|a| (a.state == State::Background, a.name.to_lowercase()));
        let text = t!("tasks-apps-open", count = apps.len());
        let note = choice(self.id).note.filter(|n| n.0.elapsed() < NOTE);
        let (text, color) = note.map_or((text, ink(1.)), |(_, note)| (note, amber()));
        p.fit([18., 8., w, 40.], &text, 25., color);
        let room = p.h - 62.;
        // The largest cells with which all apps fit.
        let need = |size: f32| {
            let across = (w / size).floor().max(1.);
            across * (room / (size * 1.12)).floor()
        };
        let mut size = 150.;
        while size > 64. && need(size) < apps.len() as f32 {
            size -= 2.
        }
        let across = (w / size).floor().max(1.) as usize;
        let down = (room / (size * 1.12)).floor().max(1.) as usize;
        let fits = across * down;
        let (wide, line) = (w / across as f32, room / down as f32);
        let page = choice(self.id).page;
        let more = apps.len() > fits;
        let each = if more { (fits - 1).max(1) } else { fits };
        let pages = apps.len().div_ceil(each);
        let page = if page < pages { page } else { 0 };
        let shown = apps.iter().skip(page * each).take(each);
        let place = |i: usize| {
            [
                18. + (i % across) as f32 * wide,
                54. + (i / across) as f32 * line,
            ]
        };
        for (i, app) in shown.enumerate() {
            let [x, y] = place(i);
            let mut face = Pen::part(p, wide - 4., line - 4.);
            let d = (line - 44.).min(wide * 0.62).max(30.);
            let left = (wide - 4. - d) / 2.;
            face.icon([left, 2.], d, app);
            if app.state != State::Running {
                let m = (d * 0.42).max(20.);
                face.fill(
                    [left + d - m * 0.62, d - m * 0.72, m, m],
                    m / 2.,
                    solid(ink(0.17)),
                );
                face.mark(
                    [left + d - m * 0.62 + m * 0.18, d - m * 0.72 + m * 0.18],
                    m * 0.64,
                    app.state,
                )
            }
            let bar = (wide - 24.).min(d * 1.25);
            let x0 = (wide - 4. - bar) / 2.;
            face.fill([x0, d + 8., bar, 6.], 3., ink(0.32));
            let part = (app.uses[CPU] / 50.).clamp(0., 1.);
            let long = if part > 0.01 {
                (bar * part).max(6.)
            } else {
                0.
            };
            let to = [x0, d + 8., long, 6.];
            let fill = face
                .area(to[0], to[1], to[2], to[3])
                .radius(3. * p.u)
                .fill(warm(self.s));
            let name = self.part(format!("bar-{}", app.key));
            face.add(glide::place(fill, &name, to.map(|v| v * p.u), None));
            self.value(
                &mut face,
                format!("icon-{}", app.key),
                [0., d + 15., wide - 4., 24.],
                &amount(CPU, app.uses[CPU]),
                20.,
                ink(1.),
                Side::Middle,
            );
            let face = self
                .moved(p, face, &app.key, [x, y, wide - 4., line - 4.])
                .label(Self::words(app));
            let name = format!("tasks-icon-{}-{}", app.key, self.id);
            let (id, app) = (self.id, (*app).clone());
            p.add(
                if reader::fronts(&app) && app.state != State::Background && !self.s.access.viewer {
                    self.tap(face, p, name, move |_| {
                        if !reader::front(&app) {
                            refuse(id)
                        }
                    })
                } else {
                    face.key(name)
                },
            )
        }
        if more {
            let [x, y] = place(fits - 1);
            let face = p
                .area(x, y, wide - 4., line - 4.)
                .center()
                .radius(16. * p.u)
                .fill(ink(0.25))
                .child(label(t!("common-more"), 22. * p.u, ink(1.)))
                .label(t!("tasks-show-more"));
            let id = self.id;
            p.add(self.tap(face, p, format!("tasks-more-{id}"), move |_| {
                choose(id, |c| c.page = (page + 1) % pages)
            }))
        }
    }
}
