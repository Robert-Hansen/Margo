//! One bar for each resource, cut by program.
use super::*;

impl View<'_> {
    pub fn share(&self, p: &mut Pen) {
        let mut lanes: Vec<Option<usize>> = kinds().map(Some).collect();
        let network = self.network();
        if network.is_some() {
            lanes.push(None)
        }
        let line = (p.h - 28.) / lanes.len() as f32;
        // Two lines of words need some height, else they share one.
        let single = line < 74.;
        let side = if single {
            214.
        } else {
            (p.w * 0.15).clamp(140., 190.)
        };
        let (x, w) = (24. + side, p.w - 48. - side);
        glide::home(&self.part("home"));

        for (i, lane) in lanes.into_iter().enumerate() {
            let y = 14. + i as f32 * line;
            let bar = [x, y + 4., w, line - 8.];
            p.fill(bar, 14., ink(0.23));
            let (name, total) = match lane {
                Some(what) => (title(what), amount(what, self.look.all[what])),
                None => (
                    t!("charts-network"),
                    speed(network.map_or(0., |n| n[0] + n[1])),
                ),
            };
            if single {
                p.text([24., y, 90., line], name, 21., ink(0.84));
                let area = [110., y, side - 100., line];
                self.value(
                    p,
                    format!("all-{i}"),
                    area,
                    &total,
                    23.,
                    ink(1.),
                    Side::Right,
                )
            } else {
                let half = line / 2.;
                p.text([24., half + y - 28., side - 12., 26.], name, 22., ink(0.84));
                let area = [24., half + y, side - 12., 34.];
                self.value(
                    p,
                    format!("all-{i}"),
                    area,
                    &total,
                    27.,
                    ink(1.),
                    Side::Left,
                )
            }
            let Some(what) = lane else {
                self.traffic(p, bar, network.unwrap_or_default());
                continue;
            };
            let full = match what {
                CPU | GPU => 100.,
                MEMORY => self.look.room,
                // Little work does not fill the bar.
                _ => self.look.all[DISK].max(20.),
            };
            self.lane(p, bar, what, full.max(0.1))
        }
    }

    /// One piece of a bar. It grows and moves along with its neighbours, and a new one opens
    /// from nothing.
    pub fn piece(&self, p: &mut Pen, name: &str, [x, y, w, h]: [f32; 4], c: Color, inside: Pen) {
        let radius: f32 = if w > 27. { 11. } else { 3. };
        let el = inside
            .done()
            .absolute(x * p.u, y * p.u)
            .clip_rounded(radius.min(w / 2.).max(0.) * p.u)
            .fill(c);
        let to = [x, y, w, h].map(|v| v * p.u);
        let from = [x, y, 0., h].map(|v| v * p.u);
        let home = self.part("home");
        p.add(glide::place(el, &self.part(name), to, Some((&home, from))).key(name.to_string()))
    }

    pub fn lane(&self, p: &mut Pen, [x, y, w, h]: [f32; 4], what: usize, full: f32) {
        let end = x + w;
        let mut at = x;
        let mut rest = self.look.rest[what];
        for app in ranked(&self.look.apps, what) {
            let part = (app.uses[what] / full * w).min(end - at);
            // What is too narrow to see counts for the rest.
            if part < 7. {
                rest += app.uses[what];
                continue;
            }
            let fill = Color::srgb(COLORS[app.color]);
            let c = readable(fill);
            let mut face = Pen::part(p, part - 3., h);
            let value = match what {
                CPU | GPU => amount(what, app.uses[what]),
                MEMORY => decimal(app.uses[what], 1),
                _ => format!("{}", app.uses[what].round()),
            };
            let size = (h * 0.5).min(24.);
            let (name, number) = (width(&app.name, size), width(&value, size));
            let space = part - 3.;
            let d = (h * 0.62).min(40.);
            let after = 14. + d + 10.;
            if space > after + name + 18. {
                face.icon([14., (h - d) / 2.], d, app);
                face.plain([after, 0., name + 4., h], &app.name, size, c, Side::Left);
                if space > after + name + number + 32. {
                    face.plain([0., 0., space - 14., h], &value, size, c, Side::Right)
                }
            } else if space > d + 8. {
                face.icon([(space - d) / 2., (h - d) / 2.], d, app)
            }
            let name = format!("share-{what}-{}", app.key);
            self.piece(p, &name, [at, y, space, h], fill, face);
            at += part
        }
        let part = (rest / full * w).min(end - at);
        if part > 6. {
            let mut face = Pen::part(p, part - 3., h);
            let size = (h * 0.44).min(22.);
            for text in [t!("tasks-rest-windows"), t!("tasks-rest")] {
                let text = if cfg!(windows) {
                    text
                } else {
                    t!("tasks-rest")
                };
                if width(text, size) + 26. < part {
                    face.middle([0., 0., part - 3., h], text, size, ink(1.));
                    break;
                }
            }
            let name = format!("share-{what} rest");
            self.piece(p, &name, [at, y, part - 3., h], ink(0.4), face)
        }
    }

    /// The network is only known for the whole computer.
    pub fn traffic(&self, p: &mut Pen, [x, y, w, h]: [f32; 4], rates: [f32; 2]) {
        let full = (rates[0] + rates[1]).max(20.);
        let mut at = x;
        let size = (h * 0.5).min(24.);
        for (name, v, fill) in [
            (t!("tasks-down"), rates[0], warm(self.s)),
            (t!("tasks-up"), rates[1], second(self.s)),
        ] {
            let part = v / full * w;
            if part < 4. {
                continue;
            }
            let mut face = Pen::part(p, part - 3., h);
            for text in [format!("{name} {}", speed(v)), name.to_string()] {
                if width(&text, size) + 24. < part {
                    face.plain(
                        [0., 0., part - 3., h],
                        &text,
                        size,
                        readable(fill),
                        Side::Middle,
                    );
                    break;
                }
            }
            let key = format!("share {name}");
            self.piece(p, &key, [at, y, part - 3., h], fill, face);
            at += part
        }
        let text = t!("tasks-all-together");
        if width(text, size) + 32. < x + w - at {
            p.right([at, y, x + w - at - 16., h], text, size, ink(0.84))
        }
    }
}
