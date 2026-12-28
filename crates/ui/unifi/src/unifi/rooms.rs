//! Who is home, and how doors and rooms are.
use super::parts::*;
use super::*;

/// How long somebody is home or away.
fn since(who: &Person) -> String {
    match (who.home, who.at) {
        (true, Some(at)) => t!("unifi-home-for", time = lasts(at)),
        (true, None) => t!("unifi-home").into(),
        (false, Some(at)) => t!("unifi-away-for", time = lasts(at)),
        (false, None) => t!("unifi-away").into(),
    }
}

impl View<'_> {
    pub fn people(&self, p: &mut Pen) {
        let all = &self.t.kept.people;
        let title = t!("widgets-unifi-home");
        if all.is_empty() {
            self.head(p, title, "", dim());
            p.lines(
                [4., 64., p.w - 8., 40.],
                t!("unifi-no-people"),
                30.,
                dim(),
                5,
            );
            return;
        }
        if let Some(Open::Person(mac)) = self.open()
            && let Some(who) = all.iter().find(|w| w.mac == *mac)
        {
            return self.person(p, who);
        }
        let home = all.iter().filter(|w| w.home).count();
        let end = t!("unifi-of", some = home, all = all.len());
        self.head(p, title, &end, dim());
        if p.h >= SMALL {
            let lines: Vec<_> = all
                .iter()
                .map(|w| Line {
                    front: Front::Face(w.name.clone(), w.home),
                    name: w.name.clone(),
                    about: since(w),
                    end: String::new(),
                    alarm: None,
                    to: Some(Open::Person(w.mac.clone())),
                    key: format!("unifi-person-{}", w.mac),
                })
                .collect();
            return self.lines(p, HEAD, "unifi-people", &lines);
        }
        let most = ((p.w + 12.) / (112. + 12.)).floor().max(1.) as usize;
        // The last place leads to those who do not fit.
        let (first, count) = match self.open() {
            _ if all.len() <= most => (0, all.len()),
            Some(Open::Rest(first)) if *first < all.len() => (*first, most.max(2) - 1),
            _ => (0, most.max(2) - 1),
        };
        let shown = &all[first..all.len().min(first + count)];
        let hidden = all.len() - shown.len();
        let w = p.w / (count + usize::from(hidden > 0)) as f32;
        let room = p.h - HEAD;
        let d = (room - 48.).min(w - 14.).clamp(60., 120.);
        let top = HEAD + ((room - d - 48.) / 2.).max(0.);
        for (i, who) in shown.iter().enumerate() {
            let mut part = Pen::part(p, w, d + 48.);
            let face = Front::Face(who.name.clone(), who.home);
            front(&mut part, [(w - d) / 2., 0.], d, &face);
            let color = if who.home { ink(1.) } else { dim() };
            part.middle([4., d + 6., w - 8., 38.], &who.name, 27., color);
            let place = part.done().radius(28. * p.u);
            let place = place.absolute(i as f32 * w * p.u, top * p.u);
            let to = self.go(Some(Open::Person(who.mac.clone())));
            let key = format!("unifi-person-{}", who.mac);
            let place = self.touch(p, place, &who.name, &key, to);
            p.add(place)
        }
        if hidden > 0 {
            let next = first + count;
            let to = (next < all.len()).then_some(Open::Rest(next));
            let mut part = Pen::part(p, w, d + 48.);
            let x = (w - d) / 2.;
            part.fill([x, 0., d, d], d / 2., ink(0.32));
            part.middle([x, 0., d, d], &format!("+{hidden}"), 34., ink(1.));
            let name = t!("common-more");
            part.middle([4., d + 6., w - 8., 38.], name, 27., dim());
            let place = part.done().radius(28. * p.u);
            let place = place.absolute(count as f32 * w * p.u, top * p.u);
            let place = self.touch(p, place, name, "unifi-more", self.go(to));
            p.add(place)
        }
    }

    fn person(&self, p: &mut Pen, who: &Person) {
        self.page(p, &who.name, &since(who), "");
        let foot = if self.acts() { WIDE + 12. } else { 0. };
        let room = p.h - 100. - foot;
        if room >= 130. {
            let y = 100. + (room - 130.) / 2.;
            front(p, [2., y], 130., &Front::Face(who.name.clone(), who.home));
            let here = self.t.clients.iter().flatten().find(|c| c.mac == who.mac);
            let near = here.and_then(|c| self.t.device(c.at.as_deref()?));
            let (title, about) = match (who.home, near) {
                (true, Some(g)) => (t!("unifi-home"), t!("unifi-near", place = g.name)),
                (true, None) => (t!("unifi-home"), String::new()),
                _ => (t!("unifi-away"), t!("unifi-phone-gone").into()),
            };
            let w = p.w - 162.;
            let area = |y: f32, h: f32| [158., y, w, h];
            if who.home && self.t.awaits("clients") {
                p.fit(area(y + 4., 56.), title, 44., ink(1.));
                self.wait(p, |p| p.bar([158., y + 62., w * 0.7, 34.], 27.))
            } else if about.is_empty() {
                p.fit(area(y, 130.), title, 44., ink(1.))
            } else {
                p.fit(area(y + 4., 56.), title, 44., ink(1.));
                p.lines(area(y + 62., 34.), &about, 27., dim(), 2);
            }
        }
        if self.acts() {
            let text = if who.home {
                t!("unifi-tell-leaves", name = who.name)
            } else {
                t!("unifi-tell-home", name = who.name)
            };
            self.tell(p, &who.mac, &text)
        }
    }

    /// What a sensor says, in a few words.
    fn says(r: &Sensor) -> String {
        if !r.online {
            return t!("unifi-no-contact").into();
        }
        if r.leak.is_some() {
            return t!("unifi-water").into();
        }
        if r.is_open() {
            return match r.changed {
                Some(at) => t!("unifi-open-for", time = lasts(at)),
                None => t!("unifi-open").into(),
            };
        }
        if r.is_door() {
            return t!("unifi-closed").into();
        }
        if r.kind == "leak" {
            return t!("unifi-dry").into();
        }
        match (r.temperature, r.humidity, r.battery) {
            (Some(_), Some(v), _) => t!("unifi-humid", amount = percent(v)),
            (_, _, Some(v)) => t!("unifi-battery", amount = percent(v)),
            _ => String::new(),
        }
    }

    /// The number of a sensor, if it has one.
    fn number(&self, r: &Sensor) -> String {
        match (r.temperature, r.humidity) {
            _ if r.is_door() || !r.online => String::new(),
            (Some(v), _) => self.t.degrees(v),
            (None, Some(v)) => percent(v),
            _ => String::new(),
        }
    }

    pub fn rooms(&self, p: &mut Pen) {
        let title = t!("widgets-unifi-rooms");
        let all = &self.t.sensors;
        if all.is_empty() {
            self.head(p, title, "", dim());
            if self.t.console.protect && self.t.awaits("sensors") {
                return self.soon_lines(p, HEAD);
            }
            p.lines(
                [4., 64., p.w - 8., 40.],
                t!("unifi-no-sensors"),
                30.,
                dim(),
                4,
            );
            return;
        }
        if let Some(wet) = self.t.leak() {
            return self.water(p, wet);
        }
        if let Some(Open::Sensor(id)) = self.open()
            && let Some(r) = all.iter().find(|r| r.id == *id)
        {
            return self.sensor(p, r);
        }
        let mut sorted: Vec<_> = all.iter().collect();
        sorted.sort_by_key(|r| (r.leak.is_none(), !r.is_open(), !r.is_door()));
        let open = all.iter().filter(|r| r.is_open()).count();
        if p.h < SMALL {
            return self.few(p, &sorted);
        }
        let end = if open > 0 {
            t!("unifi-count-open", count = open)
        } else {
            t!("unifi-all-closed").into()
        };
        let doors = all.iter().any(Sensor::is_door);
        let color = if open > 0 { pen::amber() } else { dim() };
        self.head(p, title, if doors { &end } else { "" }, color);
        let lines: Vec<_> = sorted.iter().map(|r| self.line(r)).collect();
        self.lines(p, HEAD, "unifi-sensors", &lines)
    }

    fn front(r: &Sensor) -> Front {
        let (glyph, fill) = if r.leak.is_some() {
            ("drop", Color::srgb(RED))
        } else if r.is_open() {
            ("door", Color::srgb(BROWN))
        } else if r.is_door() {
            ("door", ink(0.36))
        } else if r.temperature.is_some() {
            ("temp", Color::srgb(CYAN))
        } else {
            ("drop", ink(0.36))
        };
        Front::Tile(glyph, fill)
    }

    fn line(&self, r: &Sensor) -> Line {
        let alarm = if r.leak.is_some() {
            Some(red())
        } else {
            r.is_open().then(pen::amber)
        };
        Line {
            front: Self::front(r),
            name: r.name.clone(),
            about: Self::says(r),
            end: self.number(r),
            alarm,
            to: Some(Open::Sensor(r.id.clone())),
            key: format!("unifi-sensor-{}", r.id),
        }
    }

    /// The most important one, and the numbers of the others, in a small widget.
    fn few(&self, p: &mut Pen, sorted: &[&Sensor]) {
        let first = sorted[0];
        let mut tile = Pen::part(p, p.w, 92.);
        front(&mut tile, [2., 6.], 80., &Self::front(first));
        let end = self.number(first);
        let w = if end.is_empty() {
            0.
        } else {
            pen::width(&end, 40.) + 8.
        };
        tile.right([p.w - w - 4., 0., w, 92.], &end, 40., ink(1.));
        let room = p.w - 108. - w - 8.;
        tile.fit([104., 2., room, 46.], &first.name, 34., ink(1.));
        tile.fit([104., 48., room, 38.], &Self::says(first), 27., dim());
        let place = tile.done().radius(28. * p.u);
        let to = self.go(Some(Open::Sensor(first.id.clone())));
        let key = format!("unifi-sensor-{}", first.id);
        let place = self.touch(p, place, &first.name, &key, to);
        p.add(place);
        if p.h < 200. {
            return;
        }
        let most = (p.w / 150.).floor().max(1.) as usize;
        let others: Vec<_> = sorted[1..].iter().filter(|r| !r.is_door()).collect();
        // Closed doors only where nothing else is left to show.
        let others = if others.is_empty() {
            sorted[1..].iter().collect()
        } else {
            others
        };
        let shown = &others[..others.len().min(most)];
        let w = p.w / shown.len().max(1) as f32;
        let h = 96.;
        let y = p.h - h;
        for (i, r) in shown.iter().enumerate() {
            let mut part = Pen::part(p, w - 8., h);
            let value = if r.kind == "leak" && r.online {
                t!("unifi-dry-short").into()
            } else {
                self.number(r)
            };
            let value = if value.is_empty() {
                Self::says(r)
            } else {
                value
            };
            part.fit([4., 6., w - 16., 46.], &value, 38., ink(1.));
            part.fit([4., 52., w - 16., 36.], &r.name, 26., dim());
            let place = part.done().radius(24. * p.u);
            let place = place.absolute(i as f32 * w * p.u, y * p.u);
            let to = self.go(Some(Open::Sensor(r.id.clone())));
            let key = format!("unifi-sensor-{}", r.id);
            let place = self.touch(p, place, &r.name, &key, to);
            p.add(place)
        }
    }

    fn water(&self, p: &mut Pen, r: &Sensor) {
        let fill = Color::srgb(RED);
        let u = p.u;
        // Out to the edge of the widget, so that nobody overlooks it.
        p.add(
            p.area(-8., -8., p.w + 16., p.h + 16.)
                .radius(36. * u)
                .fill(fill),
        );
        let left = pen::Side::Left;
        p.symbol([18., 14.], 60., "drop", white());
        let title = t!("unifi-water-in", place = r.name);
        let w = p.w - 120.;
        let size = 40. * (w / pen::width(&title, 40.)).min(1.);
        if size >= 28. {
            p.plain([98., 14., w, 60.], &title, size, white(), left)
        } else {
            for (i, line) in pen::wrap(&title, 32., w, 2).into_iter().enumerate() {
                let size = 32. * (w / pen::width(&line, 32.)).min(1.);
                p.plain(
                    [98., 4. + i as f32 * 42., w, 42.],
                    &line,
                    size,
                    white(),
                    left,
                )
            }
        }
        let since = t!("unifi-since", time = when(r.leak.unwrap_or_default()));
        p.plain([22., 96., p.w - 44., 40.], &since, 30., white(), left);
        if self.acts() {
            let b = Button {
                glyph: "check",
                name: t!("unifi-seen"),
                fill: Color::srgb(0x5E1420),
                key: "unifi-seen",
            };
            let id = r.id.clone();
            let area = [14., p.h - WIDE - 10., p.w - 28., WIDE];
            self.button(p, area, &b, move |s| act(s, |hub| hub.unifi.saw(&id)))
        }
    }

    fn sensor(&self, p: &mut Pen, r: &Sensor) {
        let end = r.temperature.filter(|_| r.online && !r.is_door());
        let end = end.map(|v| self.t.degrees(v)).unwrap_or_default();
        self.page(p, &r.name, &Self::says(r), &end);
        let mut facts = Vec::new();
        if let Some(at) = r.changed.filter(|_| r.is_door()) {
            let name = if r.is_open() {
                t!("unifi-opened")
            } else {
                t!("unifi-closed")
            };
            facts.push((name, when(at)))
        }
        if let Some(v) = r.temperature.filter(|_| r.is_door()) {
            facts.push((t!("common-temperature"), self.t.degrees(v)))
        }
        if let Some(v) = r.humidity {
            facts.push((t!("unifi-humidity"), percent(v)))
        }
        if let Some(v) = r.battery {
            let low = if r.low { t!("unifi-battery-low") } else { "" };
            let text = format!("{} {low}", percent(v));
            facts.push((t!("common-battery"), text.trim().into()))
        }
        let text = if r.is_door() {
            Some(t!("unifi-tell-open").to_owned())
        } else {
            r.temperature.map(|v| {
                let (level, above) = limit(v);
                let degrees = self.t.degrees(level);
                if above {
                    t!("unifi-tell-above", degrees = degrees)
                } else {
                    t!("unifi-tell-below", degrees = degrees)
                }
            })
        };
        let asks = self.acts() && text.is_some();
        let bottom = if asks { p.h - WIDE - 12. } else { p.h };
        if bottom - 100. >= 44. {
            self.facts(p, [100., bottom], &facts)
        }
        if let Some(text) = text.filter(|_| asks) {
            self.tell(p, &r.id, &text)
        }
    }
}
