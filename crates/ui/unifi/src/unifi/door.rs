//! The doorbell and the cameras.
use super::parts::*;
use super::*;

/// How long something that a camera noticed is worth a word, in seconds.
const NOTICED: i64 = 5 * 60;

impl View<'_> {
    /// What a camera noticed a moment ago.
    fn noticed(&self, camera: &str) -> String {
        let Some((what, at)) = self.t.noticed.get(camera) else {
            return String::new();
        };
        if now() - at > NOTICED {
            return String::new();
        }
        let what = match what.as_str() {
            "person" => t!("unifi-person"),
            "vehicle" => t!("unifi-car"),
            "package" => t!("unifi-package"),
            _ => t!("unifi-animal"),
        };
        format!("{what}, {}", ago(*at).to_lowercase())
    }

    /// Turns the lamp of a camera on or off, if it has one.
    fn lamp(&self, p: &mut Pen, area: [f32; 4], c: &Camera) -> bool {
        let Some(id) = c.light.clone().filter(|_| self.acts()) else {
            return false;
        };
        let b = Button {
            glyph: "light",
            name: if c.lit {
                t!("unifi-light-off")
            } else {
                t!("unifi-light-on")
            },
            fill: if c.lit { ink(0.36) } else { warm() },
            key: "unifi-light",
        };
        self.button(p, area, &b, move |s| {
            act(s, |hub| {
                let on = hub.unifi.switch(&id);
                hub.to_unifi(json!({"op":"light","id":id,"on":on}))
            })
        });
        true
    }

    fn at_door(&self, r: &Ring) -> String {
        let camera = self.t.camera(&r.camera).or_else(|| self.t.door());
        camera.map_or_else(|| t!("unifi-door").into(), |c| c.name.clone())
    }

    pub fn bell(&self, p: &mut Pen) {
        if let Some(r) = self.t.ringing() {
            return self.somebody(p, r);
        }
        let ring = match self.open() {
            Some(Open::Ring(id)) => self.t.rings.iter().find(|r| r.id == *id),
            _ => None,
        };
        if let Some(r) = ring {
            self.picture(p, [0., 0., p.w, p.h], &r.id, 32.);
            let name = format!("{}, {}", self.at_door(r), when(r.at));
            Self::tag(p, [16., p.h - 16., p.w - 32.], &name, "");
            let back = Button {
                glyph: "left",
                name: t!("common-back"),
                fill: ink(0.32),
                key: "unifi-back",
            };
            return self.button(p, [p.w - 104., 16., 88., 88.], &back, self.go(None));
        }
        let Some(door) = self.t.door() else {
            if self.t.awaits("cameras") {
                return self.soon_bell(p);
            }
            self.head(p, t!("widgets-unifi-bell"), "", dim());
            p.lines(
                [4., 64., p.w - 8., 40.],
                t!("unifi-no-camera"),
                30.,
                dim(),
                3,
            );
            return;
        };
        let last = self.t.rings.first();
        if p.h < SMALL || p.w < 640. {
            return self.last(p, door, last);
        }
        let side = (p.w * 0.36).clamp(320., 460.);
        let wide = p.w - side - 28.;
        self.picture(p, [0., 0., wide, p.h], &door.id, 32.);
        Self::tag(
            p,
            [16., p.h - 16., wide - 32.],
            &door.name,
            &self.noticed(&door.id),
        );
        let x = p.w - side;
        let mut part = Pen::part(p, side, p.h);
        let foot = [0., p.h - WIDE, side, WIDE];
        let bottom = if self.lamp(&mut part, foot, door) {
            p.h - WIDE - 16.
        } else {
            p.h
        };
        self.head(&mut part, t!("unifi-last-rings"), "", dim());
        if self.t.rings.is_empty() {
            let area = [4., HEAD, side - 8., 40.];
            part.lines(area, t!("unifi-no-rings"), 29., dim(), 3);
        }
        let step = 118.;
        let most = ((bottom - HEAD + 10.) / step).floor().max(0.) as usize;
        for (i, r) in self.t.rings.iter().take(most).enumerate() {
            let mut line = Pen::part(p, side, step - 10.);
            self.picture(&mut line, [0., 6., 132., 96.], &r.id, 22.);
            let room = side - 132. - 70.;
            let at = local(r.at);
            line.fit(
                [154., 12., room, 44.],
                &at.format("%H:%M").to_string(),
                34.,
                ink(1.),
            );
            line.fit([154., 56., room, 36.], &day(r.at), 26., dim());
            line.symbol([side - 40., 40.], 28., "right", dim());
            let place = line.done().radius(24. * p.u);
            let place = place.absolute(0., (HEAD + i as f32 * step) * p.u);
            let to = self.go(Some(Open::Ring(r.id.clone())));
            let key = format!("unifi-ring-{}", r.id);
            let place = self.touch(p, place, &when(r.at), &key, to);
            part.add(place)
        }
        p.add(part.done().absolute(x * p.u, 0.))
    }

    /// The last ring in a small widget.
    fn last(&self, p: &mut Pen, door: &Camera, last: Option<&Ring>) {
        let shown = last.map_or(&door.id, |r| &r.id);
        let to = last.map(|r| Open::Ring(r.id.clone()));
        let tall = p.h > p.w;
        let area = if tall {
            [0., 0., p.w, p.h - 150.]
        } else {
            [0., 0., (p.w * 0.46).min(p.h * 1.4), p.h]
        };
        self.picture(p, area, shown, 28.);
        let [x, y, w] = if tall {
            [4., p.h - 138., p.w - 8.]
        } else {
            [area[2] + 24., 8., p.w - area[2] - 28.]
        };
        p.fit([x, y, w, 48.], &door.name, 36., ink(1.));
        let text = match last {
            Some(r) => t!("unifi-last-ring", time = when(r.at)),
            None => t!("unifi-no-rings").into(),
        };
        p.lines([x, y + 48., w, 38.], &text, 27., dim(), 2);
        let today = |r: &&Ring| local(r.at).date_naive() == chrono::Local::now().date_naive();
        let count = self.t.rings.iter().filter(today).count();
        if count > 0 {
            let y = if tall { y + 90. } else { p.h - 52. };
            p.fit(
                [x, y, w, 44.],
                &t!("unifi-count-today", count = count),
                31.,
                ink(1.),
            )
        }
        if to.is_some() {
            let all = p.area(0., 0., p.w, p.h).radius(28. * p.u);
            let all = self.touch(p, all, &text, "unifi-last", self.go(to));
            p.add(all)
        }
    }

    fn somebody(&self, p: &mut Pen, r: &Ring) {
        let tall = p.w < 640.;
        let low = p.h < SMALL;
        let camera = self.t.camera(&r.camera);
        // Until the picture of the ring is there, the camera has one.
        let shown = if self.t.stills.contains_key(&r.id) {
            &r.id
        } else {
            &r.camera
        };
        let name = self.at_door(r);
        let id = r.id.clone();
        let seen = move |s: &mut Deck| act(s, |hub| hub.unifi.saw(&id));
        let done = Button {
            glyph: "check",
            name: t!("unifi-seen"),
            fill: ink(0.32),
            key: "unifi-seen",
        };
        if tall || low {
            let foot = if self.acts() { WIDE + 14. } else { 0. };
            if low {
                let wide = (p.w * 0.46).min(p.h * 1.4);
                self.picture(p, [0., 0., wide, p.h], shown, 28.);
                let (x, w) = (wide + 22., p.w - wide - 24.);
                let area = [x, 6., w, 44.];
                p.lines(area, t!("unifi-somebody"), 36., pen::amber(), 3);
                if self.acts() {
                    self.button(p, [x, p.h - WIDE, w, WIDE], &done, seen)
                }
                return;
            }
            let high = p.h - foot - 76.;
            p.fit(
                [4., 0., p.w - 8., 64.],
                t!("unifi-somebody"),
                40.,
                pen::amber(),
            );
            self.picture(p, [0., 72., p.w, high], shown, 28.);
            Self::tag(p, [16., 72. + high - 16., p.w - 32.], &name, &ago(r.at));
            if self.acts() {
                self.button(p, [0., p.h - WIDE, p.w, WIDE], &done, seen)
            }
            return;
        }
        let side = (p.w * 0.36).clamp(300., 460.);
        let wide = p.w - side - 28.;
        self.picture(p, [0., 0., wide, p.h], shown, 32.);
        Self::tag(p, [16., p.h - 16., wide - 32.], &name, "");
        let mut part = Pen::part(p, side, p.h);
        part.symbol([0., 8.], 64., "bell", pen::amber());
        let used = part.lines([0., 92., side, 60.], t!("unifi-somebody"), 48., ink(1.), 3);
        part.fit([0., 104. + used, side, 40.], &ago(r.at), 29., dim());
        if self.acts() {
            let foot = [0., p.h - WIDE, side, WIDE];
            self.button(&mut part, foot, &done, seen);
            if let Some(c) = camera
                && 160. + used < p.h - WIDE * 2. - 16.
            {
                self.lamp(&mut part, [0., p.h - WIDE * 2. - 16., side, WIDE], c);
            }
        }
        p.add(part.done().absolute((p.w - side) * p.u, 0.))
    }

    pub fn cameras(&self, p: &mut Pen, chosen: &str) {
        let all = self.t.cameras_of(chosen);
        if all.is_empty() {
            if self.t.awaits("cameras") {
                return self.soon_cameras(p);
            }
            self.head(p, t!("widgets-unifi-cameras"), "", dim());
            p.lines(
                [4., 64., p.w - 8., 40.],
                t!("unifi-no-camera"),
                30.,
                dim(),
                3,
            );
            return;
        }
        let [across, down] = grid(p.w, p.h, all.len());
        let one = match self.open() {
            Some(Open::Camera(id)) => all.iter().position(|c| c.id == *id),
            _ => None,
        };
        let alone = across * down == 1;
        if let Some(i) = one.or(alone.then_some(0)) {
            return self.single(p, &all, i, alone);
        }
        let w = (p.w + GAP) / across as f32 - GAP;
        let h = (p.h + GAP) / down as f32 - GAP;
        for (i, c) in all.iter().take(across * down).enumerate() {
            let mut part = Pen::part(p, w, h);
            self.camera(&mut part, c);
            let x = (i % across) as f32 * (w + GAP);
            let y = (i / across) as f32 * (h + GAP);
            let place = part.done().radius(28. * p.u).absolute(x * p.u, y * p.u);
            let to = self.go(Some(Open::Camera(c.id.clone())));
            let place = self.touch(p, place, &c.name, &format!("unifi-camera-{}", c.id), to);
            p.add(place)
        }
    }

    /// One picture with its name, and a word when the camera is away.
    fn camera(&self, p: &mut Pen, c: &Camera) {
        let area = [0., 0., p.w, p.h];
        let about = if c.online {
            self.picture(p, area, &c.id, 28.);
            self.noticed(&c.id)
        } else {
            p.fill(area, 28., ink(0.22));
            p.middle([0., 0., p.w, p.h - 40.], t!("unifi-is-offline"), 30., red());
            String::new()
        };
        Self::tag(p, [14., p.h - 14., p.w - 28.], &c.name, &about)
    }

    fn single(&self, p: &mut Pen, all: &[&Camera], i: usize, alone: bool) {
        let c = all[i];
        self.camera(p, c);
        let step = |by: usize| {
            let next = all[(i + by) % all.len()];
            self.go(Some(Open::Camera(next.id.clone())))
        };
        let whole = p.area(0., 0., p.w, p.h).radius(28. * p.u);
        // Where there is no room for buttons, a touch goes on to the next one.
        let buttons = p.h >= 300. && p.w >= 420.;
        let whole = if !alone {
            self.touch(p, whole, t!("common-back"), "unifi-whole", self.go(None))
        } else if all.len() > 1 {
            self.touch(p, whole, t!("common-next"), "unifi-whole", step(1))
        } else {
            whole
        };
        p.add(whole);
        if !buttons || !self.acts() {
            return;
        }
        let mut x = p.w - 14.;
        if all.len() > 1 {
            for (glyph, name, key, by) in [
                ("right", t!("common-next"), "unifi-next", 1),
                (
                    "left",
                    t!("common-previous"),
                    "unifi-previous",
                    all.len() - 1,
                ),
            ] {
                x -= 92.;
                let b = Button {
                    glyph,
                    name,
                    fill: Color::srgb(0x33353C),
                    key,
                };
                self.button(p, [x, 14., 88., 88.], &b, step(by));
                x -= 8.
            }
        }
        let w = 204.;
        self.lamp(p, [x - w - 4., 14., w, 88.], c);
    }
}

fn day(at: i64) -> String {
    let days = (chrono::Local::now().date_naive() - local(at).date_naive()).num_days();
    match days {
        ..=0 => t!("dates-today").into(),
        1 => t!("dates-yesterday").into(),
        n => t!("dates-days-ago", count = n),
    }
}
