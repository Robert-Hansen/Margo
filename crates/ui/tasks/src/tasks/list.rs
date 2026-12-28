//! The list with a row for every program.
use super::*;

impl View<'_> {
    /// Buttons to turn the page, with the page between them.
    pub fn pager(&self, p: &mut Pen, x: f32, y: f32, page: usize, pages: usize) {
        for (i, (icon, name, at)) in [
            ("left", t!("common-previous-page"), 0.),
            ("right", t!("common-next-page"), 170.),
        ]
        .into_iter()
        .enumerate()
        {
            let can = if i == 0 { page > 0 } else { page + 1 < pages };
            let face = p
                .area(x + at, y - 6., TOUCH, TOUCH)
                .center()
                .radius(16. * p.u)
                .fill(ink(0.25))
                .child(icons::symbol(
                    icon,
                    26. * p.u,
                    ink(if can { 1. } else { 0.5 }),
                ))
                .label(name);
            let id = self.id;
            let to = if i == 0 { page.max(1) - 1 } else { page + 1 };
            p.add(if can {
                self.tap(face, p, format!("tasks-page-{i}-{id}"), move |_| {
                    choose(id, |c| c.page = to)
                })
            } else {
                face
            })
        }
        p.middle(
            [x + TOUCH, y, 170. - TOUCH, 56.],
            &t!("common-page-of", page = page + 1, pages = pages),
            22.,
            ink(0.9),
        )
    }

    pub fn list(&self, p: &mut Pen) {
        let picked = choice(self.id);
        if let Some(app) = self.find(picked.app.as_deref()) {
            return if p.w < 1050. {
                self.panel(p, [24., 0., p.w - 48., p.h], app, true)
            } else {
                self.side_by_side(p, app, true)
            };
        }
        let inner = p.w - 48.;
        let (head, foot) = (62., 62.);
        let rows = ((p.h - 24. - head - foot) / (TOUCH + 4.)).floor().max(1.) as usize;
        let line = ((p.h - 24. - head - foot) / rows as f32).min(92.);
        // What does not fit is left out, the least important first.
        let words = inner > 920.;
        let state = if words { 230. } else { 40. };
        let mut columns: Vec<usize> = kinds().collect();
        while columns.len() > 1 && inner - state - columns.len() as f32 * 128. < 220. {
            let order = [DISK, GPU, MEMORY];
            let Some(drop) = order.into_iter().find(|k| columns.contains(k)) else {
                break;
            };
            columns.retain(|c| *c != drop)
        }
        let count = columns.len() as f32;
        let wide = ((inner - state) * 0.62 / count).clamp(124., 210.);
        let first = 24. + inner - wide * count;
        let name = first - 24. - state;

        let sort = columns.get(number(self.s, self.id)).copied().unwrap_or(CPU);
        let apps = ranked(&self.look.apps, sort);
        let pages = apps.len().div_ceil(rows);
        let page = picked.page.min(pages - 1);

        p.fit(
            [24., 12., name - 12., head],
            t!("widgets-open-apps"),
            32.,
            ink(1.),
        );
        if words {
            p.text(
                [24. + name, 12., state, head],
                t!("tasks-state"),
                23.,
                ink(0.8),
            );
        }
        for (i, &what) in columns.iter().enumerate() {
            let on = what == sort;
            let mut face = p
                .area(first + i as f32 * wide, 6., wide - 6., TOUCH)
                .label(t!("tasks-sort-by", what = title(what)));
            let mut inside = row()
                .size((wide - 6.) * p.u, TOUCH * p.u)
                .center_y()
                .pt((TOUCH - head) * p.u)
                .justify_end()
                .pr(14. * p.u)
                .gap(8. * p.u);
            if on {
                inside = inside.child(arrow(14. * p.u, warm(self.s)))
            }
            face = face.child(inside.child(label(
                title(what),
                23. * p.u,
                ink(if on { 1. } else { 0.8 }),
            )));
            let id = self.id;
            p.add(
                self.tap(face, p, format!("tasks-sort-{what}-{id}"), move |s| {
                    set_number(s, id, i);
                    choose(id, |c| c.page = 0)
                }),
            )
        }
        for (r, app) in apps.iter().skip(page * rows).take(rows).enumerate() {
            let y = 12. + head + r as f32 * line;
            let mut face = Pen::part(p, inner, line - 4.);
            let tall = line - 4.;
            let d = 44.;
            face.icon([0., (tall - d) / 2.], d, app);
            face.fit([58., 0., name - 70., tall], &app.name, 27., ink(1.));
            face.mark([name, tall / 2. - 11.], 22., app.state);
            if words {
                let c = if app.state == State::Hung {
                    amber()
                } else {
                    ink(0.92)
                };
                face.fit(
                    [name + 32., 0., state - 44., tall],
                    state_name(app.state),
                    23.,
                    c,
                );
            }
            for (i, &what) in columns.iter().enumerate() {
                let full = [60., 60., (self.look.room / 4.).max(2.), 60.][what];
                let v = app.uses[what];
                let area = [first - 24. + i as f32 * wide, 2., wide - 6., tall - 4.];
                let cell = face
                    .area(area[0], area[1], area[2], area[3])
                    .radius(12. * face.u);
                let name = self.part(format!("heat-{}-{what}", app.key));
                face.add(glide::fill(cell, &name, heat(self.s, v / full)));
                let quiet = v < [0.5, 0.5, 0., 0.05][what];
                self.value(
                    &mut face,
                    format!("use-{}-{what}", app.key),
                    [area[0], area[1], area[2] - 14., area[3]],
                    &amount(what, v),
                    25.,
                    ink(if quiet { 0.8 } else { 1. }),
                    Side::Right,
                );
            }
            let face = self
                .moved(p, face, &app.key, [24., y, inner, tall])
                .label(Self::words(app));
            let (id, key) = (self.id, app.key.clone());
            let name = format!("tasks-row-{key}-{id}");
            p.add(self.tap(face, p, name, move |_| {
                let key = key.clone();
                choose(id, |c| c.app = Some(key))
            }))
        }
        let y = p.h - foot - 6.;
        let mut x = 24.;
        if pages > 1 {
            self.pager(p, x, y, page, pages);
            x += 262.
        }
        if let Some([down, up]) = self.network() {
            let text = t!("tasks-network", down = speed(down), up = speed(up));
            p.fit([x, y, p.w - 24. - x, 56.], &text, 22., ink(0.84))
        }
    }

    /// Puts a part of the widget in its place, or lets it glide there from its last one.
    pub fn moved(&self, p: &Pen, face: Pen, name: &str, [x, y, w, h]: [f32; 4]) -> El {
        let el = face.done().absolute(x * p.u, y * p.u);
        let to = [x, y, w, h].map(|v| v * p.u);
        glide::place(el, &self.part(name), to, None)
    }

    /// What the row of an app says, for a screen reader.
    pub fn words(app: &App) -> String {
        let mut text = format!("{}, {}", app.name, state_name(app.state));
        for what in kinds() {
            text += &format!(", {} {}", title(what), amount(what, app.uses[what]))
        }
        text
    }
}
