//! The internet, the equipment, and what is new in the network.
use super::parts::*;
use super::*;

/// From this height on a small widget has room for the numbers below the graph.
const NUMBERS: f32 = 310.;

/// The speed that fills a graph at least, so that a quiet hour does not look busy.
pub const LEAST: f32 = 0.05;

/// What both lines of the graph show, as large as fits.
pub fn graph(p: &mut Pen, [x, y, w, h]: [f32; 4], trail: &[(i64, f32, f32)], at: Option<i64>) {
    if trail.len() < 2 || w < 40. || h < 40. {
        return;
    }
    let most = trail.iter().map(|m| m.1.max(m.2)).fold(LEAST, f32::max);
    let first = trail[0].0;
    let long = (trail[trail.len() - 1].0 - first).max(1) as f32;
    let across = |at: i64| (at - first) as f32 / long * w;
    let line = |pick: fn(&(i64, f32, f32)) -> f32| -> Vec<[f32; 2]> {
        let point = |m: &(i64, f32, f32)| [across(m.0), h - 4. - (h - 12.) * pick(m) / most];
        let points = trail.iter().map(point);
        points.map(|at| at.map(|v| v * p.u)).collect()
    };
    let (down, up) = (line(|m| m.1), line(|m| m.2));
    let mut under = down.clone();
    under.extend([[w, h], [0., h]].map(|at| at.map(|v| v * p.u)));
    let mut shape = Shape::new().fill(under, sky().alpha(0.24)).stroke_with(
        down,
        false,
        4. * p.u,
        LineCap::Round,
        sky(),
    );
    // Only every second part, so that both lines can be told apart without their colours.
    let long = up.len().div_ceil(60);
    for part in up.chunks(long * 2).filter(|part| part.len() > long) {
        let part = &part[..=long];
        shape = shape.stroke_with(part.to_vec(), false, 4. * p.u, LineCap::Round, orange())
    }
    if let Some(at) = at {
        let x = across(at.max(first)) * p.u;
        let mark = vec![[x, 0.], [x, h * p.u]];
        shape = shape.stroke_with(mark, false, 3. * p.u, LineCap::Round, ink(1.))
    }
    let place = canvas(shape).absolute(x * p.u, y * p.u);
    p.add(place.size(w * p.u, h * p.u))
}

/// A speed and its unit, without needless digits. It comes in megabits a second.
pub fn rate(v: f32) -> (String, &'static str) {
    let small = (v * 1000.).round();
    if (1. ..1000.).contains(&small) {
        (language::decimal(small, 0), t!("unifi-kilobits"))
    } else {
        let digits = usize::from((1. ..10.).contains(&v));
        (language::decimal(v, digits), t!("unifi-megabits"))
    }
}

/// How wide a speed is: its arrow, its number and its unit.
fn wide(size: f32, v: f32) -> f32 {
    let (number, unit) = rate(v);
    size * 0.52 + 22. + pen::width(&number, size) + pen::width(unit, size * 0.33) + 4.
}

/// An arrow, a number and its unit in the given width.
fn speed(p: &mut Pen, [x, y, w]: [f32; 3], size: f32, glyph: &str, v: f32, right: bool) {
    let (number, unit) = rate(v);
    let whole = wide(size, v);
    let k = (w / whole).min(1.);
    let (size, arrow, small) = (size * k, size * 0.52 * k, size * 0.33 * k);
    let h = size * 1.2;
    let x = if right { x + w - whole * k } else { x };
    let color = if glyph == "down" { sky() } else { orange() };
    p.symbol([x, y + (h - arrow) / 2.], arrow, glyph, color);
    let x = x + arrow + 10. * k;
    let number_w = pen::width(&number, size) + 4.;
    p.text([x, y, number_w + 8., h], &number, size, ink(1.));
    let x = x + number_w + 8. * k;
    let unit_w = pen::width(unit, small) + 4.;
    p.text([x, y + size * 0.26, unit_w, size * 0.7], unit, small, dim())
}

/// The size at which both speeds fit side by side. It stays when they get another digit.
pub fn beside(w: f32, size: f32) -> f32 {
    let half = w / 2. - 12.;
    size * (half / wide(size, 888.)).min(1.)
}

/// Both speeds in one row.
pub fn both(p: &mut Pen, y: f32, size: f32, [down, up]: [f32; 2]) {
    let half = p.w / 2. - 12.;
    speed(p, [2., y, half], size, "down", down, false);
    speed(p, [p.w - half - 2., y, half], size, "up", up, true)
}

/// How a small widget is divided: the size of its speeds, and where the graph and the numbers
/// below it start. Without room for the numbers they start at its end.
pub fn small(w: f32, h: f32) -> (f32, f32, f32) {
    let end = if h >= NUMBERS { h - 84. } else { h };
    let size = beside(w, ((end - 56.) * 0.36).min(84.));
    (size, 56. + size * 1.2 + 8., end)
}

impl View<'_> {
    pub fn internet(&self, p: &mut Pen) {
        let name = t!("unifi-internet");
        let Some(flow) = &self.t.flow else {
            self.head(p, name, "", dim());
            if self.t.awaits("flow") {
                return self.soon_internet(p);
            }
            p.lines(
                [4., 64., p.w - 8., 40.],
                t!("unifi-no-gateway"),
                30.,
                dim(),
                3,
            );
            return;
        };
        if let Some(since) = flow.out {
            return Self::outage(p, since);
        }
        match self.open() {
            Some(Open::Clients) if p.h >= NUMBERS => self.connected(p),
            _ if p.h < SMALL => self.little(p, flow),
            _ => self.speeds(p, flow),
        }
    }

    fn outage(p: &mut Pen, since: i64) {
        p.symbol([4., 4.], 52., "globe", red());
        let title = t!("unifi-no-internet");
        p.fit([74., 0., p.w - 78., 60.], title, 48., ink(1.));
        let y = p.h - 52.;
        let area = [4., 84., p.w - 8., 40.];
        if y > 200. {
            p.lines(area, t!("unifi-no-internet-help"), 31., dim(), 3);
        }
        let long = lasts(since);
        let w = pen::width(&long, 34.) + 8.;
        p.right([p.w - w - 4., y, w, 48.], &long, 34., red());
        let text = t!("unifi-since", time = when(since));
        p.fit([4., y, p.w - w - 20., 48.], &text, 31., ink(1.))
    }

    /// The moment that somebody touched on the graph.
    fn moment<'a>(&self, flow: &'a Flow) -> Option<&'a (i64, f32, f32)> {
        match self.open() {
            Some(Open::Moment(at)) => flow.trail.iter().find(|m| m.0 == *at),
            _ => None,
        }
    }

    /// The name, and how many are connected or which moment is shown, if there is room for it.
    fn little_head(&self, p: &mut Pen, moment: Option<i64>, count: bool) {
        let name = t!("unifi-internet");
        let words = match (moment, &self.t.clients) {
            (Some(at), _) => ago(at),
            (None, Some(all)) if count => t!("unifi-count-connected", count = all.len()),
            _ => String::new(),
        };
        let long = pen::width(&words, 28.);
        let fits = pen::width(name, 36.) + long + 70. < p.w;
        let words = if fits { words.as_str() } else { "" };
        let color = if moment.is_some() { ink(1.) } else { dim() };
        let left = self.head(p, name, words, color);
        if moment.is_none() && self.t.ready() {
            let gap = if words.is_empty() { 20. } else { 28. };
            dot(p, [left - gap, 26.], green());
            self.rhythm(p, left - gap)
        }
    }

    /// Says beside the title how often there are new numbers, so that they do not look stuck.
    fn rhythm(&self, p: &mut Pen, end: f32) {
        if self.t.note.is_some() {
            return;
        }
        let x = 4. + pen::width(t!("unifi-internet"), 36.) + 18.;
        let all = [t!("unifi-updates-every"), t!("unifi-every")];
        let fits = |text: &&&str| x + pen::width(text, 24.) + 14. < end;
        if let Some(text) = all.iter().find(fits) {
            p.fit([x, 4., end - x - 10., 48.], text, 24., dim())
        }
    }

    fn little(&self, p: &mut Pen, flow: &Flow) {
        let counts = self.open() == Some(&Open::Counts);
        let moment = self.moment(flow);
        let at = moment.map(|m| m.0);
        let (size, top, end) = small(p.w, p.h);
        let below = end < p.h;
        self.little_head(p, at, !counts && !below);
        let numbers = self.numbers(flow);
        // Where a finger flips the widget. On the graph it chooses a moment.
        let mut flips = p.h;
        if counts {
            let facts = numbers.map(|(value, name)| (name, value));
            self.facts(p, [60., p.h], &facts)
        } else {
            let now = moment.map_or([flow.down, flow.up], |m| [m.1, m.2]);
            both(p, 56., size, now);
            let area = [2., top, p.w - 4., end - top - if below { 8. } else { 0. }];
            graph(p, area, &flow.trail, at);
            if self.slide(p, area, &flow.trail, at) {
                flips = top
            }
            if below {
                flips = flips.min(end);
                // Those that do not fit are behind a touch.
                let fits = |n: &usize| {
                    let room = (p.w / *n as f32 - 12.) * 1.15;
                    let long = |(value, name): &(String, &str)| {
                        pen::width(value, 40.).max(pen::width(name, 26.))
                    };
                    numbers[..*n].iter().all(|n| long(n) <= room)
                };
                let most = [3, 2].into_iter().find(fits).unwrap_or(1);
                let w = p.w / most as f32;
                for (i, (value, name)) in numbers.into_iter().take(most).enumerate() {
                    let x = 4. + i as f32 * w;
                    self.value(p, [x, end, w - 12., 46.], &value);
                    p.fit([x, end + 46., w - 12., 36.], name, 26., dim())
                }
                let row = p.area(0., end, p.w, 84.).radius(28. * p.u);
                let go = self.go(Some(Open::Clients));
                let row = self.touch(p, row, t!("unifi-connected"), "unifi-clients", go);
                p.add(row)
            }
        }
        let to = (!counts).then_some(Open::Counts);
        let all = p.area(0., 0., p.w, flips).radius(28. * p.u);
        let all = self.touch(p, all, t!("unifi-internet"), "unifi-flip", self.go(to));
        p.add(all)
    }

    /// How many are connected, the most of the last hour, and since when the internet is there.
    fn numbers(&self, flow: &Flow) -> [(String, &'static str); 3] {
        let online = flow.since.map_or_else(|| "–".into(), lasts);
        let (peak, unit) = rate(flow.peak);
        [
            (self.count(), t!("unifi-connected")),
            (format!("{peak} {unit}"), t!("unifi-peak")),
            (online, t!("unifi-online")),
        ]
    }

    fn speeds(&self, p: &mut Pen, flow: &Flow) {
        let moment = self.moment(flow);
        let (mut down, mut up) = (flow.down, flow.up);
        let end = match moment {
            Some(m) => {
                (down, up) = (m.1, m.2);
                ago(m.0)
            }
            None if self.t.ready() => t!("unifi-is-online").into(),
            None => String::new(),
        };
        let left = self.head(p, t!("unifi-internet"), &end, ink(1.));
        if moment.is_none() && self.t.ready() {
            dot(p, [left - 28., 26.], green());
            self.rhythm(p, left - 28.)
        }
        let size = beside(p.w, 92.);
        both(p, 72., size, [down, up]);
        let bottom = p.h - 116.;
        let area = [2., 204., p.w - 4., bottom - 226.];
        graph(p, area, &flow.trail, moment.map(|m| m.0));
        self.slide(p, area, &flow.trail, moment.map(|m| m.0));
        let w = (p.w - 24.) / 3.;
        let mut tile = Pen::part(p, w, 116.);
        tile.fill([0., 0., w, 116.], 28., ink(0.26));
        let area = [22., 14., w - 40., 48.];
        self.value(&mut tile, area, &self.count());
        let text = t!("unifi-connected");
        let end = (pen::width(text, 26.) + 4.).min(w - 68.);
        tile.fit([22., 64., end, 38.], text, 26., dim());
        tile.symbol([28. + end, 72.], 22., "right", dim());
        let tile = tile.done().radius(28. * p.u).absolute(0., bottom * p.u);
        let go = self.go(Some(Open::Clients));
        let tile = self.touch(p, tile, text, "unifi-clients", go);
        p.add(tile);
        for (i, (value, name)) in self.numbers(flow).into_iter().skip(1).enumerate() {
            let x = (i + 1) as f32 * (w + 12.) + 16.;
            p.fit([x, bottom + 14., w - 20., 48.], &value, 40., ink(1.));
            p.fit([x, bottom + 64., w - 20., 38.], name, 26., dim())
        }
    }

    /// A touch on the graph shows the numbers of that moment, and the same one ends it.
    /// Says whether there is room for that.
    fn slide(
        &self,
        p: &mut Pen,
        area: [f32; 4],
        trail: &[(i64, f32, f32)],
        now: Option<i64>,
    ) -> bool {
        if self.still || !self.acts() || trail.len() < 2 || area[3] < TOUCH {
            return false;
        }
        let [x, y, w, h] = area;
        let id = self.item.id;
        let u = p.u;
        let times: Vec<_> = trail.iter().map(|m| m.0).collect();
        let place = p.area(x, y, w, h).role("button");
        let place = place
            .label(t!("unifi-last-hour"))
            .key(format!("unifi-graph-{id}"));
        p.add(
            place
                .cursor(rune::Cursor::Pointer)
                .on_drag(move |s: &mut Deck, d, tx| {
                    let (first, last) = (times[0], times[times.len() - 1]);
                    let at = first + ((last - first) as f32 * (d.x / d.w).clamp(0., 1.)) as i64;
                    let near = times.iter().min_by_key(|t| (**t - at).abs()).copied();
                    page_drag(s, d, tx, u, &|s| {
                        let same = |t: i64| now.is_some_and(|now| (now - t).abs() <= 60);
                        act(s, |hub| match near {
                            Some(t) if !same(t) => {
                                hub.unifi.open.insert(id, Open::Moment(t));
                            }
                            _ => {
                                hub.unifi.open.remove(&id);
                            }
                        })
                    })
                })
                .touch_drag_axis(true),
        );
        true
    }

    /// Where a client is connected, and how.
    fn place(&self, c: &Client) -> String {
        let how = if c.wifi {
            t!("unifi-wifi")
        } else {
            t!("unifi-cable")
        };
        let at = c.at.as_deref().and_then(|id| self.t.device(id));
        at.map_or_else(|| how.into(), |g| format!("{how}, {}", g.name))
    }

    /// How many are connected. Empty until that is known.
    fn count(&self) -> String {
        match &self.t.clients {
            Some(all) => all.len().to_string(),
            None if self.t.awaits("clients") => String::new(),
            None => "–".into(),
        }
    }

    /// A large number, or its shape while it is on the way.
    fn value(&self, p: &mut Pen, area: [f32; 4], value: &str) {
        if value.is_empty() {
            let [x, y, w, h] = area;
            self.wait(p, |p| p.bar([x, y, w.min(96.), h], 40.))
        } else {
            p.fit(area, value, 40., ink(1.))
        }
    }

    fn connected(&self, p: &mut Pen) {
        if self.t.awaits("clients") {
            self.page(p, "", "", "");
            self.wait(p, |p| p.bar([110., 0., (p.w - 122.).min(240.), 88.], 34.));
            return self.soon_lines(p, 104.);
        }
        let all = self.t.clients.clone().unwrap_or_default();
        let wifi = all.iter().filter(|c| c.wifi).count();
        let title = t!("unifi-count-connected", count = all.len());
        let about = t!(
            "unifi-wifi-and-cable",
            wifi = wifi,
            cable = all.len() - wifi
        );
        self.page(p, &title, &about, "");
        let line = |c: &Client| Line {
            front: Front::Tile(
                looks(&c.name),
                Color::srgb(if c.wifi { TEAL } else { BLUE }),
            ),
            name: called(c).into(),
            about: self.place(c),
            end: String::new(),
            alarm: None,
            to: None,
            key: String::new(),
        };
        let lines: Vec<_> = all.iter().map(line).collect();
        self.lines(p, 104., "unifi-connected", &lines)
    }

    pub fn equipment(&self, p: &mut Pen) {
        let Some(all) = &self.t.gear else {
            self.head(p, t!("widgets-unifi-equipment"), "", dim());
            if self.t.awaits("gear") {
                return self.soon_lines(p, HEAD);
            }
            p.lines(
                [4., 64., p.w - 8., 40.],
                t!("unifi-no-network"),
                30.,
                dim(),
                4,
            );
            return;
        };
        if let Some(Open::Gear(id)) = self.open()
            && let Some(g) = self.t.device(id)
        {
            return self.device(p, g);
        }
        let gone = |g: &&Gear| g.state == State::Offline && !self.t.restarts(&g.id);
        let off = all.iter().filter(gone).count();
        let end = if off > 0 {
            t!("unifi-count-offline", count = off)
        } else {
            t!("unifi-all-online").into()
        };
        let color = if off > 0 { red() } else { dim() };
        self.head(p, t!("unifi-equipment"), &end, color);
        let rank = |g: &&Gear| {
            let kind = ["gateway", "switch", "wifi"];
            let kind = kind.iter().position(|k| *k == g.kind).unwrap_or(9);
            (!gone(g), kind)
        };
        let mut sorted: Vec<_> = all.iter().collect();
        sorted.sort_by_key(rank);
        let lines: Vec<_> = sorted
            .into_iter()
            .map(|g| {
                let off = gone(&g);
                let (glyph, fill) = match g.kind.as_str() {
                    "gateway" => ("router", BLUE),
                    "switch" => ("switch", CYAN),
                    _ => ("wifi", TEAL),
                };
                Line {
                    front: Front::Tile(glyph, Color::srgb(if off { RED } else { fill })),
                    name: g.name.clone(),
                    about: self.does(g),
                    end: String::new(),
                    alarm: off.then(red),
                    to: Some(Open::Gear(g.id.clone())),
                    key: format!("unifi-gear-{}", g.id),
                }
            })
            .collect();
        self.lines(p, HEAD, "unifi-gear", &lines)
    }

    /// How a device does, in a few words.
    fn does(&self, g: &Gear) -> String {
        if self.t.restarts(&g.id) {
            return t!("unifi-restarting").into();
        }
        match g.state {
            State::Offline => match g.seen {
                Some(at) => t!("unifi-offline-for", time = lasts(at)),
                None => t!("unifi-is-offline").into(),
            },
            State::Busy => t!("unifi-busy").into(),
            State::Online => {
                let clients = self.t.clients.as_ref();
                match (g.kind.as_str(), clients, self.t.ports.get(&g.id)) {
                    ("gateway", Some(all), _) => t!("unifi-count-connected", count = all.len()),
                    ("wifi", Some(_), _) => t!("unifi-count-wifi", count = self.t.at(&g.id)),
                    (_, _, Some(ports)) if !ports.is_empty() => {
                        let used = ports.iter().filter(|p| p.up).count();
                        t!("unifi-ports-used", used = used, all = ports.len())
                    }
                    _ => t!("unifi-is-online").into(),
                }
            }
        }
    }

    fn device(&self, p: &mut Pen, g: &Gear) {
        let restarts = self.t.restarts(&g.id);
        let off = g.state == State::Offline;
        self.page(p, &g.name, &self.does(g), "");
        if restarts {
            let mut y = 104.;
            if p.h >= SMALL {
                p.symbol([4., 112.], 72., "refresh", sky());
                y = 204.
            }
            let area = [4., y, p.w - 8., 52.];
            let used = p.lines(area, t!("unifi-back-soon"), 38., ink(1.), 2);
            let help = t!("unifi-back-soon-help");
            if y + used + 100. < p.h {
                p.lines([4., y + used + 14., p.w - 8., 40.], help, 30., dim(), 4);
            }
            return;
        }
        let bottom = p.h - if self.acts() { WIDE } else { 0. };
        if off {
            let mut top = 108.;
            if let Some(seen) = g.seen.filter(|_| bottom - top >= 60.) {
                self.facts(p, [top, top + 56.], &[(t!("unifi-last-seen"), when(seen))]);
                top += 72.
            }
            if bottom - top >= 120. {
                p.lines(
                    [4., top, p.w - 8., 40.],
                    t!("unifi-offline-help"),
                    30.,
                    dim(),
                    3,
                );
            }
            if self.acts() {
                self.tell(p, &g.id, t!("unifi-tell-back"))
            }
            return;
        }
        let one = Some(&self.t.one).filter(|o| o.id == g.id);
        let soon = one.is_none() && !self.t.none.contains("one");
        let running = match one.and_then(|o| o.since) {
            Some(at) => lasts(at),
            None if soon => String::new(),
            None => "–".into(),
        };
        let count = if g.kind == "gateway" || self.t.clients.is_none() {
            self.count()
        } else {
            self.t.at(&g.id).to_string()
        };
        let mut top = 116.;
        if bottom - top >= 100. {
            let half = p.w / 2.;
            let facts = [
                (count, t!("unifi-connected")),
                (running, t!("unifi-running")),
            ];
            for (i, (value, name)) in facts.into_iter().enumerate() {
                let x = 4. + i as f32 * half;
                self.value(p, [x, top, half - 16., 48.], &value);
                p.fit([x, top + 48., half - 16., 38.], name, 27., dim())
            }
            top += 110.
        }
        for (name, value) in [
            (t!("unifi-processor"), one.and_then(|o| o.cpu)),
            (t!("common-memory"), one.and_then(|o| o.memory)),
        ] {
            if soon && bottom - top >= 92. {
                p.fit([4., top, p.w - 150., 42.], name, 29., dim());
                self.wait(p, |p| {
                    p.bar([p.w - 74., top, 70., 42.], 29.);
                    p.bone([4., top + 50., p.w - 8., 18.], 9.)
                });
                top += 96.;
                continue;
            }
            let Some(value) = value.filter(|_| bottom - top >= 92.) else {
                continue;
            };
            let text = percent(value);
            p.right([p.w - 134., top, 130., 42.], &text, 29., ink(1.));
            p.fit([4., top, p.w - 150., 42.], name, 29., dim());
            p.fill([4., top + 50., p.w - 8., 18.], 9., ink(0.32));
            let full = (p.w - 8.) * (value / 100.).clamp(0.02, 1.);
            p.fill([4., top + 50., full, 18.], 9., sky());
            top += 96.
        }
        if self.acts() {
            let b = Button {
                glyph: "refresh",
                name: t!("unifi-hold-restart"),
                fill: ink(0.32),
                key: "unifi-restart",
            };
            let id = g.id.clone();
            self.hold(p, [0., bottom, p.w, WIDE], &b, move |s| {
                act(s, |hub| {
                    hub.unifi.restart(&id);
                    hub.to_unifi(json!({"op":"restart","id":id}))
                })
            })
        }
    }

    fn known(&self, p: &mut Pen, area: [f32; 4], mac: &str) {
        let b = Button {
            glyph: "check",
            name: t!("unifi-know"),
            fill: blue(),
            key: "unifi-know",
        };
        let (mac, id) = (mac.to_owned(), self.item.id);
        self.button(p, area, &b, move |s| {
            act(s, |hub| {
                hub.unifi.know(&mac);
                hub.unifi.open.remove(&id);
                hub.keep_unifi()
            })
        })
    }

    /// When and how something joined.
    fn joined(c: &Client) -> String {
        let how = if c.wifi {
            t!("unifi-on-wifi")
        } else {
            t!("unifi-on-cable")
        };
        match c.since {
            Some(at) => format!("{}, {how}", ago(at)),
            None => how.into(),
        }
    }

    pub fn news(&self, p: &mut Pen) {
        let all = self.t.strangers();
        let clients = self.t.clients.iter().flatten();
        if let Some(Open::Client(mac)) = self.open()
            && let Some(c) = clients.clone().find(|c| c.mac == *mac)
        {
            return self.stranger(p, c);
        }
        let unknown = Front::Tile("ask", Color::srgb(BROWN));
        let Some(first) = all.first() else {
            return self.calm(p);
        };
        let acts = self.acts();
        let bottom = if acts { p.h - WIDE } else { p.h };
        if p.h < SMALL {
            let mut tile = Pen::part(p, p.w, 92.);
            front(&mut tile, [2., 6.], 80., &unknown);
            tile.fit([104., 2., p.w - 108., 46.], called(first), 36., ink(1.));
            tile.fit(
                [104., 48., p.w - 108., 38.],
                &Self::joined(first),
                27.,
                dim(),
            );
            let to = self.go(Some(Open::Client(first.mac.clone())));
            let tile = tile.done().radius(28. * p.u);
            let tile = self.touch(p, tile, called(first), "unifi-stranger", to);
            p.add(tile);
            if acts {
                self.known(p, [0., bottom, p.w, WIDE], &first.mac)
            }
            return;
        }
        let end = if all.len() > 1 {
            t!("unifi-count-new", count = all.len())
        } else {
            String::new()
        };
        self.head(p, t!("unifi-new-title"), &end, pen::amber());
        let high = if acts { 252. } else { 124. };
        p.fill([0., HEAD, p.w, high], 32., ink(0.24));
        let mut tile = Pen::part(p, p.w - 28., 96.);
        front(&mut tile, [8., 8.], 80., &unknown);
        let room = p.w - 28. - 160.;
        tile.fit([108., 6., room, 44.], called(first), 33., ink(1.));
        tile.fit([108., 50., room, 36.], &Self::joined(first), 26., dim());
        tile.symbol([p.w - 28. - 40., 34.], 28., "right", dim());
        let place = tile.done().radius(28. * p.u);
        let place = place.absolute(14. * p.u, (HEAD + 14.) * p.u);
        let to = self.go(Some(Open::Client(first.mac.clone())));
        let place = self.touch(p, place, called(first), "unifi-stranger", to);
        p.add(place);
        if acts {
            self.known(p, [20., HEAD + 124., p.w - 40., WIDE], &first.mac)
        }
        let mut lines: Vec<_> = all[1..]
            .iter()
            .map(|c| Line {
                front: unknown.clone(),
                name: called(c).into(),
                about: Self::joined(c),
                end: String::new(),
                alarm: None,
                to: Some(Open::Client(c.mac.clone())),
                key: format!("unifi-new-{}", c.mac),
            })
            .collect();
        lines.extend(self.earlier());
        let top = HEAD + high + 18.;
        if p.h - top >= 90. && !lines.is_empty() {
            self.lines(p, top, "unifi-earlier", &lines)
        }
    }

    /// The devices that joined before and that the person knows.
    fn earlier(&self) -> Vec<Line> {
        let line = |m: &Met| Line {
            front: Front::Tile(looks(&m.name), ink(0.36)),
            name: if m.name.is_empty() {
                t!("unifi-known").into()
            } else {
                m.name.clone()
            },
            about: when(m.at),
            end: String::new(),
            alarm: None,
            to: None,
            key: String::new(),
        };
        self.t.kept.met.iter().map(line).collect()
    }

    fn calm(&self, p: &mut Pen) {
        self.head(p, t!("unifi-new-title"), "", dim());
        let mut tile = Pen::part(p, p.w, 92.);
        if self.t.awaits("clients") {
            let w = p.w;
            self.wait(&mut tile, |p| {
                p.entry([2., 0., w - 2., 92.], 80., false, 0.6)
            })
        } else {
            let check = Front::Tile("check", Color::srgb(TEAL));
            front(&mut tile, [2., 6.], 80., &check);
            let room = p.w - 108.;
            tile.fit([104., 2., room, 46.], t!("unifi-nothing-new"), 33., ink(1.));
            let help = t!("unifi-nothing-new-help");
            tile.fit([104., 48., room, 38.], help, 26., dim())
        }
        p.add(tile.done().absolute(0., HEAD * p.u));
        let (top, lines) = (HEAD + 110., self.earlier());
        if p.h - top >= 90. && !lines.is_empty() {
            self.lines(p, top, "unifi-earlier", &lines)
        }
    }

    fn stranger(&self, p: &mut Pen, c: &Client) {
        let about = c
            .since
            .map(|at| t!("unifi-joined", time = ago(at)))
            .unwrap_or_default();
        self.page(p, called(c), &about, "");
        let at = c.at.as_deref().and_then(|id| self.t.device(id));
        let how = if c.wifi {
            t!("unifi-wifi")
        } else {
            t!("unifi-cable")
        };
        let mut facts = vec![(t!("unifi-how"), how.to_owned())];
        if let Some(g) = at {
            facts.insert(0, (t!("unifi-connected-to"), g.name.clone()))
        }
        if !c.ip.is_empty() {
            facts.push((t!("common-address"), c.ip.clone()))
        }
        if let Some(at) = c.since {
            facts.push((t!("unifi-since-word"), when(at)))
        }
        let new = self.acts() && self.t.strangers().iter().any(|s| s.mac == c.mac);
        let bottom = if new { p.h - WIDE } else { p.h };
        self.facts(p, [100., bottom - 12.], &facts);
        if new {
            self.known(p, [0., bottom, p.w, WIDE], &c.mac)
        }
    }
}
