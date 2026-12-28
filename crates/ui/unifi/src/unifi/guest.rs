//! The WiFi for guests, and the ports of a switch.
use super::parts::*;
use super::*;
use qrcodegen::{QrCode, QrCodeEcc};

/// How long a new code may work, in minutes.
const TIMES: [u64; 3] = [60, 1_440, 10_080];

/// The empty border that phones need around the picture, in its dots.
const BORDER: i32 = 3;

/// The picture that phones read, on white as they expect it.
fn picture(p: &mut Pen, [x, y, d]: [f32; 3], text: &str) {
    let Ok(code) = QrCode::encode_text(text, QrCodeEcc::Medium) else {
        return;
    };
    p.fill([x, y, d, d], (d * 0.06).min(28.), white());
    let count = code.size();
    let dot = d * p.u / (count + 2 * BORDER) as f32;
    let mut shape = Shape::new();
    for row in 0..count {
        let mut from = None;
        // Dots beside each other are one piece, so that no fine lines appear between them.
        for column in 0..=count {
            let dark = code.get_module(column, row);
            if dark && from.is_none() {
                from = Some(column)
            } else if !dark && let Some(first) = from.take() {
                let at = |n: i32| (n + BORDER) as f32 * dot;
                let (left, right) = (at(first), at(column));
                let (top, bottom) = (at(row), at(row + 1) + 0.25);
                let piece = vec![[left, top], [right, top], [right, bottom], [left, bottom]];
                shape = shape.fill(piece, Color::srgb(0))
            }
        }
    }
    let place = canvas(shape).absolute(x * p.u, y * p.u);
    p.add(place.size(d * p.u, d * p.u))
}

/// How long a code works, in words.
fn long(minutes: u64) -> String {
    match minutes {
        10_080 => t!("unifi-week").into(),
        m if m % 1_440 == 0 && m > 0 => t!("dates-days", count = m / 1_440),
        m if m % 60 == 0 => t!("common-hours", count = m / 60),
        m => t!("common-minutes", count = m),
    }
}

/// The digits of a code in two parts, as UniFi writes them.
fn digits(code: &str) -> String {
    if code.len() == 10 && code.is_ascii() {
        format!("{}-{}", &code[..5], &code[5..])
    } else {
        code.into()
    }
}

impl View<'_> {
    pub fn guest(&self, p: &mut Pen) {
        let title = t!("unifi-guest");
        let Some(wifi) = &self.t.wifi else {
            if self.t.awaits("wifi") {
                if p.h >= SMALL {
                    self.head(p, title, "", dim());
                }
                return self.soon_guest(p);
            }
            self.head(p, title, "", dim());
            p.lines(
                [4., 64., p.w - 8., 40.],
                t!("unifi-no-guest"),
                30.,
                dim(),
                5,
            );
            return;
        };
        let Some(text) = invitation(wifi) else {
            self.head(p, title, "", dim());
            let help = if wifi.name.is_empty() {
                t!("unifi-no-guest")
            } else {
                t!("unifi-guest-company")
            };
            p.lines([4., 64., p.w - 8., 40.], help, 30., dim(), 5);
            return;
        };
        let open = self.open();
        if open == Some(&Open::Times) && wifi.portal {
            return self.times(p);
        }
        let small = p.h < SMALL;
        if open == Some(&Open::Large) {
            let d = p.w.min(p.h);
            return self.scan(p, [(p.w - d) / 2., (p.h - d) / 2., d], &text, false);
        }
        let code = self.t.code.as_ref().filter(|_| wifi.portal);
        let words = |code: &Code| match code.until {
            Some(at) => t!("unifi-code-until", time = when(at)),
            None => t!("unifi-code-valid", time = long(code.minutes)),
        };
        if small && p.w > p.h * 1.5 {
            let d = p.h;
            self.scan(p, [0., 0., d], &text, true);
            let (x, w) = (d + 24., p.w - d - 24.);
            if let Some(code) = code {
                let digits = digits(&code.code);
                let size = (38. * w / pen::width(&digits, 38.)).min(38.) * 0.98;
                p.fit([x, 4., w, 48.], &digits, size, ink(1.));
                // Above the button there may be room for one line only.
                let most = if p.h - WIDE > 54. + 62. { 2 } else { 1 };
                let size = if most == 1 { 22. } else { 26. };
                p.lines([x, 54., w, 36.], &words(code), size, dim(), most);
            } else {
                p.fit([x, 4., w, 48.], &wifi.name, 34., ink(1.));
                p.fit([x, 54., w, 36.], t!("unifi-scan"), 26., dim())
            }
            if wifi.portal {
                self.renew(p, [x, p.h - WIDE, w, WIDE])
            }
            return;
        }
        if small {
            let d = p.w.min(p.h);
            return self.scan(p, [(p.w - d) / 2., (p.h - d) / 2., d], &text, true);
        }
        self.head(p, title, &wifi.name, dim());
        let bottom = p.h - 116.;
        let d = (bottom - HEAD - 28.).min(p.w - 8.);
        let y = HEAD + (bottom - HEAD - d) / 2. - 4.;
        self.scan(p, [(p.w - d) / 2., y, d], &text, true);
        let button = if wifi.portal && self.acts() {
            (p.w * 0.42).clamp(150., 280.)
        } else {
            0.
        };
        let room = p.w - button - 20.;
        match code {
            Some(code) => {
                p.fit(
                    [4., bottom + 14., room, 48.],
                    &digits(&code.code),
                    40.,
                    ink(1.),
                );
                p.fit([4., bottom + 64., room, 38.], &words(code), 27., dim())
            }
            None if wifi.portal => {
                p.lines(
                    [4., bottom + 20., room, 72.],
                    t!("unifi-no-code"),
                    28.,
                    dim(),
                    2,
                );
            }
            None => p.middle([4., bottom, p.w - 8., 110.], t!("unifi-scan"), 30., dim()),
        }
        if button > 0. {
            self.renew(p, [p.w - button, bottom + 4., button, WIDE])
        }
    }

    /// The picture. A touch makes it larger, or small again.
    fn scan(&self, p: &mut Pen, [x, y, d]: [f32; 3], text: &str, grows: bool) {
        picture(p, [x, y, d], text);
        let to = grows.then_some(Open::Large);
        let over = p.area(x, y, d, d).radius(28. * p.u);
        let over = self.touch(p, over, t!("unifi-scan"), "unifi-scan", self.go(to));
        p.add(over)
    }

    fn renew(&self, p: &mut Pen, area: [f32; 4]) {
        if !self.acts() {
            return;
        }
        let b = Button {
            glyph: "",
            name: t!("unifi-new-code"),
            fill: ink(0.32),
            key: "unifi-code",
        };
        if self.t.making.is_some() {
            let (name, fill) = (t!("common-waiting"), ink(0.2));
            let wait = face(p, area, &Button { name, fill, ..b });
            return p.add(wait);
        }
        self.button(p, area, &b, self.go(Some(Open::Times)))
    }

    fn times(&self, p: &mut Pen) {
        self.page(p, t!("unifi-new-code"), t!("unifi-how-long"), "");
        let beside = p.h < SMALL;
        let count = TIMES.len() as f32;
        for (i, minutes) in TIMES.into_iter().enumerate() {
            let i = i as f32;
            let area = if beside {
                let w = (p.w - 14. * (count - 1.)) / count;
                [i * (w + 14.), p.h - WIDE, w, WIDE]
            } else {
                let h = ((p.h - 108. + 14.) / count - 14.).min(120.);
                [0., 108. + i * (h + 14.), p.w, h]
            };
            let name = long(minutes);
            let key = format!("unifi-time-{minutes}");
            let b = Button {
                glyph: "",
                name: &name,
                fill: ink(0.32),
                key: &key,
            };
            let id = self.item.id;
            self.button(p, area, &b, move |s| {
                act(s, |hub| {
                    hub.unifi.open.remove(&id);
                    hub.unifi.making = Some(std::time::Instant::now());
                    hub.to_unifi(json!({"op":"code","minutes":minutes}))
                })
            })
        }
    }

    pub fn ports(&self, p: &mut Pen, chosen: &str) {
        if self.opens_device(p) {
            return;
        }
        let title = t!("widgets-unifi-ports");
        let Some(device) = self.t.switch_of(chosen) else {
            self.head(p, title, "", dim());
            if self.t.awaits("gear") {
                return self.soon_ports(p);
            }
            p.lines(
                [4., 64., p.w - 8., 40.],
                t!("unifi-no-switch"),
                30.,
                dim(),
                3,
            );
            return;
        };
        let Some(all) = self.t.ports.get(&device.id) else {
            self.head(p, &device.name, "", dim());
            return self.soon_ports(p);
        };
        if let Some(Open::Port(number)) = self.open()
            && let Some(port) = all.iter().find(|p| p.number == *number)
        {
            return self.port(p, device, port);
        }
        let gives = all.iter().any(|p| p.power);
        // A narrow one has no room for the words. The bolts on the ports say it too.
        if gives && p.w > 480. {
            self.marked(p, &device.name, t!("unifi-gives-power"), dim(), "bolt");
        } else {
            self.head(p, &device.name, "", dim());
        }
        // As many rows as it takes for tiles that a finger can hit.
        let room = p.h - HEAD;
        let most = ((p.w + 12.) / (76. + 12.)).floor().max(1.) as usize;
        let rows = all.len().div_ceil(most).max(1);
        let across = all.len().div_ceil(rows).max(1);
        let w = (p.w + 12.) / across as f32 - 12.;
        let h = ((room + 12.) / rows as f32 - 12.).clamp(TOUCH / 0.85, 240.);
        let whole = (h + 12.) * rows as f32 - 12.;
        let first = ((room - whole) / 2.).max(0.);
        let on = |port: &Port| self.t.on_port(&device.id, port.number);
        let names = all.iter().map(on);
        let names = names.map(|on| on.name.map_or_else(Vec::new, |name| label(&name, w, h)));
        let names: Vec<_> = names.collect();
        // The same for all, so that the speeds stay in line.
        let low = names.iter().map(Vec::len).max().unwrap_or(0) as f32 * 28.;
        let parts = all.iter().enumerate().map(|(i, port)| {
            let x = (i % across) as f32 * (w + 12.);
            let y = first + (i / across) as f32 * (h + 12.);
            let name = t!("unifi-port", number = port.number);
            let key = format!("unifi-port-{}", port.number);
            let open = self.go(Some(Open::Port(port.number)));
            let face = tile(p, w, h, port, &names[i], low);
            let face = self.touch(p, face, &name, &key, open);
            el().absolute(x * p.u, y * p.u).child(face)
        });
        let parts = parts.collect();
        self.scroll(p, [HEAD, first + whole], "unifi-ports", parts)
    }

    fn port(&self, p: &mut Pen, device: &Gear, port: &Port) {
        let number = t!("unifi-port", number = port.number);
        let on = self.t.on_port(&device.id, port.number);
        let title = match &on.name {
            Some(name) => format!("{number} · {name}"),
            None => number,
        };
        let many = on.macs.len() > 1;
        let cycles = self.t.cycles(&device.id, port.number);
        let speed = port.speed.map(|v| {
            if v < 1000 {
                t!("unifi-mbit", speed = v)
            } else {
                let g = v as f64 / 1000.;
                t!(
                    "unifi-gbit",
                    speed = language::decimal(g, usize::from(g.fract() > 0.))
                )
            }
        });
        let about = match speed {
            _ if cycles => t!("unifi-power-off").into(),
            Some(speed) if many => {
                let count = t!("unifi-count-connected", count = on.macs.len());
                format!("{speed}, {count}")
            }
            Some(speed) if port.power => t!("unifi-with-power", speed = speed),
            Some(speed) => speed,
            None => t!("unifi-port-empty").into(),
        };
        self.page(p, &title, &about, "");
        let power = port.power && !cycles && self.acts();
        if many && !cycles {
            let low = if power { WIDE + 14. } else { 0. };
            let mut part = Pen::part(p, p.w, p.h - low);
            // Without room for a line the button is what counts.
            if part.h >= 180. {
                self.plugged(&mut part, 104., &on);
                p.add(part.done())
            }
            if !power {
                return;
            }
        }
        if power {
            let b = Button {
                glyph: "bolt",
                name: t!("unifi-hold-power"),
                fill: warm(),
                key: "unifi-power",
            };
            let (id, number) = (device.id.clone(), port.number);
            return self.hold(p, [0., p.h - WIDE, p.w, WIDE], &b, move |s| {
                act(s, |hub| {
                    hub.unifi.cycle(&id, number);
                    hub.to_unifi(json!({"op":"power","id":id,"port":number}))
                })
            });
        }
        let text = if cycles {
            t!("unifi-power-back")
        } else if port.up {
            t!("unifi-own-power")
        } else {
            t!("unifi-port-free")
        };
        let mut x = 4.;
        let y = 100. + ((p.h - 100. - 80.) / 2.).max(0.);
        if cycles {
            p.symbol([4., y + 2.], 36., "refresh", pen::amber());
            x = 56.
        }
        p.lines([x, y, p.w - x - 4., 40.], text, 30., ink(0.94), 2);
    }
}

/// The size of the names on ports.
const NAME: f32 = 21.;

/// The name of what is on a port, when it fits on the port without a cut.
fn label(name: &str, w: f32, h: f32) -> Vec<String> {
    if name.is_empty() || h < 190. {
        return Vec::new();
    }
    let lines = pen::wrap(name, NAME, w - 14., 3);
    let whole = lines.join(" ") == name && lines.len() < 3;
    if whole && lines.iter().all(|l| pen::width(l, NAME) <= w - 10.) {
        lines
    } else {
        Vec::new()
    }
}

/// One port: its number, how fast it is, what is on it, and whether it gives power.
fn tile(whole: &Pen, w: f32, h: f32, port: &Port, name: &[String], low: f32) -> El {
    let mut p = Pen::part(whole, w, h);
    let fill = Color::srgb(0x1C4F94);
    let color = if port.up {
        p.fill([0., 0., w, h], 22., fill);
        white()
    } else {
        let u = p.u;
        let line = p.area(1., 1., w - 2., h - 2.);
        p.add(line.radius(22. * u).border(3. * u, ink(0.42)));
        dim()
    };
    let number = port.number.to_string();
    let speed = port.speed.map_or_else(|| "–".into(), unifi::speed);
    let middle = pen::Side::Middle;
    let size = |text: &str, size: f32| size * ((w - 10.) / pen::width(text, size)).min(1.);
    // Low tiles only have room for the number and the bolt.
    if h < 120. {
        let bolt = port.power;
        let area = [0., 0., if bolt { w - 26. } else { w }, h];
        p.plain(area, &number, size(&number, 30.), color, middle);
        if bolt {
            p.symbol(
                [w - 38., (h - 26.) / 2.],
                26.,
                "bolt",
                Color::srgb(0xFFC24A),
            )
        }
        return p.done().radius(22. * whole.u);
    }
    for (i, line) in name.iter().enumerate() {
        let y = h - low - 12. + i as f32 * 28.;
        p.plain([4., y, w - 8., 28.], line, NAME, color, middle)
    }
    let h = h - low;
    let part = h / 3.;
    p.plain([0., 6., w, part], &number, 26., color, middle);
    let area = [0., part, w, part];
    p.plain(area, &speed, size(&speed, 34.), color, middle);
    if port.power {
        let at = [(w - 32.) / 2., part * 2. + (part - 36.) / 2.];
        p.symbol(at, 32., "bolt", Color::srgb(0xFFC24A))
    }
    p.done().radius(22. * whole.u)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_code_is_easy_to_read() {
        assert_eq!(digits("4821390557"), "48213-90557");
        assert_eq!(digits("12"), "12");
    }

    #[test]
    fn times_are_in_words() {
        for (minutes, text) in [
            (60, "1 hour"),
            (1_440, "1 day"),
            (4_320, "3 days"),
            (10_080, "1 week"),
            (90, "90 minutes"),
        ] {
            assert_eq!(long(minutes), text);
        }
    }
}
