//! Everything that is connected: where, how fast, and a way to keep it out.
use super::network::{LEAST, beside, both, graph, rate};
use super::parts::*;
use super::*;
use chrono::{Days, Local, NaiveTime};

/// How high the buttons that choose what is listed are.
const CHIP: f32 = TOUCH / 0.85;
/// From this width on a line has room for its graph.
const GRAPHS: f32 = 640.;
/// Below this width the speed stands under the name, which needs the whole line.
const NARROW: f32 = 500.;
/// The hour at which a block until tomorrow ends.
const MORNING: u32 = 6;

/// One line: something that is connected or blocked.
struct Row {
    mac: String,
    name: String,
    wifi: bool,
    /// Its WiFi or network, as far as the console tells.
    net: String,
    /// What it is connected to.
    at: Option<String>,
    since: Option<i64>,
    /// Both directions together, in megabits a second.
    speed: Option<f32>,
    blocked: Option<Blocked>,
}

/// How long a device can be blocked.
#[derive(Clone, Copy)]
enum Span {
    Hour,
    Tomorrow,
    Always,
}

impl Span {
    fn until(self) -> Option<i64> {
        match self {
            Self::Hour => Some(now() + 60 * 60),
            Self::Tomorrow => {
                let day = Local::now().date_naive() + Days::new(1);
                let at = day.and_time(NaiveTime::from_hms_opt(MORNING, 0, 0)?);
                Some(at.and_local_timezone(Local).earliest()?.timestamp())
            }
            Self::Always => None,
        }
    }
}

/// A speed with its unit, in few characters.
fn pace(v: f32) -> String {
    let (number, unit) = rate(v);
    // In a list the tenths would only disturb.
    let number = if v >= 1. {
        language::decimal(v, 0)
    } else {
        number
    };
    format!("{number} {unit}")
}

/// How much was sent and received.
fn amount(bytes: u64) -> String {
    let mb = bytes as f64 / 1e6;
    if mb < 1000. {
        t!("unifi-megabytes", amount = language::decimal(mb, 0))
    } else {
        let gb = mb / 1000.;
        t!(
            "unifi-gigabytes",
            amount = language::decimal(gb, usize::from(gb < 100.))
        )
    }
}

/// How well a WiFi reaches a device.
fn signal(v: f32) -> &'static str {
    if v >= -60. {
        t!("unifi-signal-strong")
    } else if v >= -72. {
        t!("unifi-signal-good")
    } else {
        t!("unifi-signal-weak")
    }
}

/// How long something stays blocked.
fn ends(b: &Blocked) -> String {
    match b.until {
        None => t!("unifi-blocked").into(),
        Some(at) if local(at).date_naive() > Local::now().date_naive() => {
            t!("unifi-blocked-tomorrow").into()
        }
        Some(at) => t!("unifi-blocked-until", time = when(at)),
    }
}

fn fits(row: &Row, filter: &Filter) -> bool {
    let on = row.blocked.is_none();
    match filter {
        Filter::All => true,
        Filter::Wifi(name) => on && row.wifi && (name.is_empty() || row.net == *name),
        Filter::Net(name) => on && !row.wifi && row.net == *name,
        Filter::Cable => on && !row.wifi,
        Filter::Blocked => !on,
    }
}

/// What can be chosen, as far as it leads somewhere.
fn filters(rows: &[Row]) -> Vec<Filter> {
    let names = |wifi: bool| {
        let on = rows
            .iter()
            .filter(|r| r.blocked.is_none() && r.wifi == wifi);
        let mut all: Vec<_> = on.map(|r| r.net.clone()).collect();
        all.sort();
        all.dedup();
        all
    };
    let mut all = vec![Filter::All];
    all.extend(names(true).into_iter().map(Filter::Wifi));
    let cable = names(false);
    if !cable.is_empty() {
        all.push(Filter::Cable)
    }
    // With one network all cables are the same.
    if cable.len() > 1 {
        let named = cable.into_iter().filter(|name| !name.is_empty());
        all.extend(named.map(Filter::Net))
    }
    if rows.iter().any(|r| r.blocked.is_some()) {
        all.push(Filter::Blocked)
    }
    all
}

fn called_filter(filter: &Filter) -> &str {
    match filter {
        Filter::All => t!("unifi-all"),
        Filter::Wifi(name) if name.is_empty() => t!("unifi-wifi"),
        Filter::Wifi(name) | Filter::Net(name) => name,
        Filter::Cable => t!("unifi-cable"),
        Filter::Blocked => t!("unifi-blocked"),
    }
}

/// The last hour in one line, for a list.
fn spark(p: &mut Pen, [x, y, w, h]: [f32; 4], trail: &[(i64, f32, f32)]) {
    let (Some(first), Some(last)) = (trail.first(), trail.last()) else {
        return;
    };
    if last.0 == first.0 {
        return;
    }
    let most = trail.iter().map(|m| m.1 + m.2).fold(LEAST, f32::max);
    let long = (last.0 - first.0) as f32;
    let point = |m: &(i64, f32, f32)| {
        let across = (m.0 - first.0) as f32 / long * w;
        [across, h - 3. - (h - 6.) * (m.1 + m.2) / most].map(|v| v * p.u)
    };
    let points: Vec<_> = trail.iter().map(point).collect();
    let line = Shape::new().stroke_with(points, false, 3. * p.u, LineCap::Round, sky());
    let place = canvas(line).absolute(x * p.u, y * p.u);
    p.add(place.size(w * p.u, h * p.u))
}

impl View<'_> {
    /// Everything that is listed, the fastest first and what is blocked last.
    fn rows_of(&self) -> Vec<Row> {
        let blocked = self.t.blocked();
        let mut rows = Vec::new();
        for c in self.t.clients.iter().flatten() {
            let talk = self.t.talk(&c.mac);
            let gone = talk.is_some_and(|t| t.gone.is_some());
            if gone || blocked.iter().any(|b| b.mac == c.mac) {
                continue;
            }
            let net = talk.map(|t| if c.wifi { &t.wifi } else { &t.net });
            let speed = talk.and_then(|t| match (t.down, t.up) {
                (None, None) => None,
                (a, b) => Some(a.unwrap_or(0.) + b.unwrap_or(0.)),
            });
            rows.push(Row {
                mac: c.mac.clone(),
                name: called(c).into(),
                wifi: c.wifi,
                net: net.cloned().unwrap_or_default(),
                at: c.at.clone(),
                since: c.since,
                speed,
                blocked: None,
            })
        }
        let rank = |r: &Row| r.speed.unwrap_or(-1.);
        rows.sort_by(|a, b| {
            let names = || a.name.to_lowercase().cmp(&b.name.to_lowercase());
            rank(b).total_cmp(&rank(a)).then_with(names)
        });
        rows.extend(blocked.into_iter().map(|b| Row {
            mac: b.mac.clone(),
            name: if b.name.is_empty() {
                t!("unifi-unknown").into()
            } else {
                b.name.clone()
            },
            wifi: false,
            net: String::new(),
            at: None,
            since: None,
            speed: None,
            blocked: Some(b),
        }));
        rows
    }

    /// Where a device is: its network, and what it is connected to where there is room.
    fn whereabouts(&self, r: &Row, whole: bool) -> String {
        let net = if !r.net.is_empty() {
            &r.net
        } else if r.wifi {
            t!("unifi-wifi")
        } else {
            t!("unifi-cable")
        };
        let at = r.at.as_deref().and_then(|id| self.t.device(id));
        match at.filter(|_| whole) {
            Some(g) => format!("{net}, {}", g.name),
            None => net.into(),
        }
    }

    /// Draws the page of one device, if one is open.
    fn opened(&self, p: &mut Pen, rows: &[Row]) -> bool {
        let find = |mac: &String| rows.iter().find(|r| r.mac == *mac);
        match self.open() {
            Some(Open::Device(mac)) if let Some(r) = find(mac) => self.one(p, r),
            Some(Open::Block(mac)) if let Some(r) = find(mac) => self.spans(p, r),
            _ => return false,
        }
        true
    }

    /// The same for a widget that lists no devices itself.
    pub fn opens_device(&self, p: &mut Pen) -> bool {
        matches!(self.open(), Some(Open::Device(_) | Open::Block(_)))
            && self.opened(p, &self.rows_of())
    }

    /// Everything on one port: the computer that holds the others, then the fastest first.
    pub fn plugged(&self, p: &mut Pen, top: f32, on: &Plugged) {
        let mut rows = self.rows_of();
        rows.retain(|r| on.macs.contains(&r.mac));
        rows.sort_by_key(|r| on.host.as_ref() != Some(&r.mac));
        for r in &mut rows {
            // The page says already which switch it is.
            r.at = None
        }
        self.devices_from(p, top, &rows.iter().collect::<Vec<_>>())
    }

    fn devices_from(&self, p: &mut Pen, top: f32, rows: &[&Row]) {
        self.list(p, top, "unifi-devices", rows.len(), |p, w, h, i| {
            let r = rows[i];
            let key = format!("unifi-device-{}", r.mac);
            let open = self.go(Some(Open::Device(r.mac.clone())));
            self.touch(p, self.row(p, w, h, r), &r.name, &key, open)
        })
    }

    pub fn devices(&self, p: &mut Pen) {
        let title = t!("widgets-unifi-devices");
        if self.t.clients.is_none() {
            self.head(p, title, "", dim());
            if self.t.awaits("clients") {
                return self.soon_devices(p);
            }
            let area = [4., HEAD, p.w - 8., 40.];
            p.lines(area, t!("unifi-no-network"), 30., dim(), 4);
            return;
        }
        let rows = self.rows_of();
        if self.opened(p, &rows) {
            return;
        }
        let on = rows.iter().filter(|r| r.blocked.is_none()).count();
        self.head(p, title, &t!("unifi-count-connected", count = on), dim());
        let mut filter = Filter::All;
        let mut top = HEAD;
        if p.h >= SMALL {
            let all = filters(&rows);
            let chosen = self.t.filters.get(&self.item.id);
            // The last one of its kind may have left.
            if let Some(chosen) = chosen.filter(|c| all.contains(c)) {
                filter = chosen.clone()
            }
            self.chips(p, &rows, &all, &filter);
            top += CHIP + 14.
        }
        let shown: Vec<_> = rows.iter().filter(|r| fits(r, &filter)).collect();
        if shown.is_empty() {
            let area = [4., top + 10., p.w - 8., 40.];
            p.lines(area, t!("unifi-nothing-here"), 30., dim(), 2);
            return;
        }
        self.devices_from(p, top, &shown)
    }

    /// What can be listed, with how many there are. A finger moves them where they need more room.
    fn chips(&self, p: &mut Pen, rows: &[Row], all: &[Filter], now: &Filter) {
        let mut x = 0.;
        let mut parts = Vec::new();
        for filter in all {
            let count = rows.iter().filter(|r| fits(r, filter)).count().to_string();
            let name = called_filter(filter);
            let (name_w, count_w) = (pen::width(name, 28.) + 6., pen::width(&count, 28.) + 6.);
            let w = name_w + count_w + 58.;
            let mut chip = Pen::part(p, w, CHIP);
            let fill = if filter == now { blue() } else { ink(0.24) };
            chip.fill([0., 0., w, CHIP], CHIP / 2., fill);
            let color = if filter == now {
                pen::over(fill)
            } else {
                ink(1.)
            };
            let left = pen::Side::Left;
            chip.plain([24., 0., name_w, CHIP], name, 28., color, left);
            let area = [34. + name_w, 0., count_w, CHIP];
            chip.plain(area, &count, 28., color.alpha(0.8), left);
            let face = chip.done().radius(CHIP / 2. * p.u);
            let (id, to) = (self.item.id, filter.clone());
            let key = match filter {
                Filter::All => "unifi-filter-all".into(),
                Filter::Cable => "unifi-filter-cable".into(),
                Filter::Blocked => "unifi-filter-blocked".into(),
                Filter::Wifi(name) => format!("unifi-filter-wifi-{name}"),
                Filter::Net(name) => format!("unifi-filter-net-{name}"),
            };
            let face = self.touch(p, face, name, &key, move |s| {
                act(s, |hub| {
                    hub.unifi.filters.insert(id, to.clone());
                })
            });
            parts.push(el().absolute(x * p.u, 0.).child(face));
            x += w + 10.
        }
        let whole = x - 10.;
        let inside = el().size(whole * p.u, CHIP * p.u).children(parts);
        let mut place = row().size(p.w * p.u, CHIP * p.u);
        if whole > p.w && !self.still {
            place = place
                .scroll_x()
                .scroll_x_wheel(true)
                .scroll_mouse_drag(true)
                .scroll_edge_fade(34. * p.u)
        } else {
            place = place.clip_rounded(CHIP / 2. * p.u)
        }
        let key = format!("unifi-filters-{}", self.item.id);
        let place = place.child(inside);
        p.add(el().absolute(0., HEAD * p.u).key(key).child(place))
    }

    fn row(&self, whole: &Pen, w: f32, h: f32, r: &Row) -> El {
        let mut p = Pen::part(whole, w, h);
        let d = (h - 18.).min(78.);
        let (glyph, fill) = match (&r.blocked, r.wifi) {
            (Some(_), _) => (looks(&r.name), RED),
            (_, true) => (looks(&r.name), TEAL),
            _ => (looks(&r.name), BLUE),
        };
        let tile = Front::Tile(glyph, Color::srgb(fill));
        front(&mut p, [2., (h - d) / 2.], d, &tile);
        let mut end = w - 42.;
        p.symbol([end + 4., (h - 28.) / 2.], 28., "right", dim());
        if let Some(v) = r.speed.filter(|_| w >= NARROW) {
            let text = pace(v);
            // The same place for all, so that the graphs lie below each other.
            let room = pen::width(&pace(888.), 30.).max(pen::width(&text, 30.)) + 6.;
            end -= room;
            p.right([end, 0., room - 4., h], &text, 30., ink(1.));
            end -= 14.
        }
        if w >= GRAPHS && r.blocked.is_none() {
            let wide = (w * 0.2).min(240.);
            let trail = self.t.trail(&r.mac);
            spark(&mut p, [end - wide, h * 0.24, wide, h * 0.52], trail);
            end -= wide + 18.
        }
        let left = d + 24.;
        let (about, color) = match &r.blocked {
            Some(b) => (ends(b), red()),
            None => (self.about(r, w, end - left), dim()),
        };
        let area = |y, h| [left, y, end - left, h];
        p.fit(area(h / 2. - 39., 42.), &r.name, 31., ink(1.));
        p.fit(area(h / 2. + 2., 34.), &about, 26., color);
        p.done().radius(28. * whole.u)
    }

    /// As much about a device as its line has room for.
    fn about(&self, r: &Row, w: f32, room: f32) -> String {
        let [whole, net] = [true, false].map(|whole| self.whereabouts(r, whole));
        let since = r.since.map(lasts).unwrap_or_default();
        let speed = r.speed.filter(|_| w < NARROW).map(pace);
        let speed = speed.unwrap_or_default();
        let ways = [
            [&speed, &whole, &since],
            [&speed, &net, &since],
            [&speed, &net, &String::new()],
        ];
        let join = |parts: [&String; 3]| {
            let parts = parts.into_iter().filter(|p| !p.is_empty());
            parts.cloned().collect::<Vec<_>>().join(", ")
        };
        let mut all = ways.into_iter().map(join);
        let fits = all.find(|text| pen::width(text, 26.) <= room);
        let least = if speed.is_empty() { &net } else { &speed };
        fits.unwrap_or_else(|| least.clone())
    }

    /// One device, with what it does and what can be done about it.
    fn one(&self, p: &mut Pen, r: &Row) {
        let talk = self.t.talk(&r.mac).filter(|_| r.blocked.is_none());
        let about = match &r.blocked {
            Some(b) => ends(b),
            None => self.whereabouts(r, true),
        };
        let mut bottom = self.answers(p, r, talk) - 14.;
        // The speed here is often higher than that of the internet.
        if p.h >= SMALL && talk.is_some_and(|t| t.down.is_some()) {
            let area = [4., bottom - 66., p.w - 8., 32.];
            p.lines(area, t!("unifi-with-home"), 24., dim(), 2);
            bottom -= 74.
        }
        let speeds = talk.and_then(|t| Some([t.down?, t.up?]));
        let top = 104.;
        let low = bottom - top < 64.;
        // Too low for the large numbers, one says enough.
        let end = r.speed.filter(|_| low && p.w >= 420.);
        self.page(p, &r.name, &about, &end.map(pace).unwrap_or_default());
        if low {
            return;
        }
        if r.blocked.is_some() {
            let area = [4., top + 6., p.w - 8., 40.];
            let most = ((bottom - top) / 40.).floor() as usize;
            p.lines(area, t!("unifi-is-blocked"), 30., dim(), most.clamp(1, 4));
            return;
        }
        let facts = self.details(r, talk);
        // Beside each other where it is wide, and otherwise below.
        let split = p.w >= 860. && bottom - top >= 150.;
        let side = if split { p.w * 0.42 } else { p.w };
        let left = if split { p.w - side - 32. } else { p.w };
        let mut y = top;
        if let Some(both_ways) = speeds {
            let mut part = Pen::part(p, left, p.h);
            let size = beside(left, 64.);
            both(&mut part, y, size, both_ways);
            y += size * 1.2 + 10.;
            let room = if split {
                bottom - y
            } else {
                // The numbers below it keep their place.
                bottom - y - facts.len() as f32 * 48. - 14.
            };
            if room >= 60. {
                graph(
                    &mut part,
                    [2., y, left - 4., room],
                    self.t.trail(&r.mac),
                    None,
                );
                y += room + 14.
            }
            p.add(part.done().absolute(0., 0.))
        }
        let from = if split { top } else { y };
        if bottom - from >= 44. {
            let facts: Vec<_> = facts.iter().map(|(n, v)| (*n, v.clone())).collect();
            let mut part = Pen::part(p, side, p.h);
            self.facts(&mut part, [from, bottom], &facts);
            p.add(part.done().absolute((p.w - side) * p.u, 0.))
        }
    }

    /// What is known about a device, the most important first.
    fn details(&self, r: &Row, talk: Option<&Talk>) -> Vec<(&'static str, String)> {
        let mut all = Vec::new();
        if let Some(at) = r.since {
            all.push((t!("unifi-connected"), lasts(at)))
        }
        if let Some(bytes) = talk.and_then(|t| t.used) {
            all.push((t!("unifi-used-since"), amount(bytes)))
        }
        if let Some(v) = talk.and_then(|t| t.signal) {
            all.push((t!("unifi-signal"), signal(v).into()))
        }
        if let Some(port) = talk.and_then(|t| t.port) {
            all.push((t!("unifi-name-port"), port.to_string()))
        }
        let client = self.t.clients.iter().flatten().find(|c| c.mac == r.mac);
        if let Some(c) = client.filter(|c| !c.ip.is_empty()) {
            all.push((t!("unifi-address"), c.ip.clone()))
        }
        all
    }

    /// The buttons at the bottom of a device. Returns where they begin.
    fn answers(&self, p: &mut Pen, r: &Row, talk: Option<&Talk>) -> f32 {
        if !self.acts() || !self.t.steers() {
            return p.h;
        }
        let top = p.h - WIDE;
        let mac = r.mac.clone();
        if r.blocked.is_some() {
            let b = Button {
                glyph: "check",
                name: t!("unifi-allow"),
                fill: blue(),
                key: "unifi-allow",
            };
            self.button(p, [0., top, p.w, WIDE], &b, move |s| {
                act(s, |hub| {
                    hub.unifi.allow(&mac);
                    hub.to_unifi(json!({"op":"allow","id":mac}))
                })
            });
            return top;
        }
        if talk.is_some_and(|t| t.me) {
            let area = [4., top + 14., p.w - 8., 36.];
            p.lines(area, t!("unifi-own-computer"), 28., dim(), 3);
            return top;
        }
        // What is on a cable would be back at once.
        let half = if r.wifi { (p.w - 14.) / 2. } else { p.w };
        let b = Button {
            glyph: "",
            name: t!("unifi-block"),
            fill: Color::srgb(RED),
            key: "unifi-block",
        };
        let open = self.go(Some(Open::Block(mac.clone())));
        self.button(p, [0., top, half, WIDE], &b, open);
        if r.wifi {
            let b = Button {
                glyph: "",
                name: t!("unifi-hold-disconnect"),
                fill: ink(0.32),
                key: "unifi-kick",
            };
            self.hold(p, [half + 14., top, half, WIDE], &b, move |s| {
                act(s, |hub| {
                    hub.unifi.say(t!("unifi-disconnected"));
                    hub.to_unifi(json!({"op":"kick","id":mac}))
                })
            })
        }
        top
    }

    /// For how long a device is to be blocked.
    fn spans(&self, p: &mut Pen, r: &Row) {
        let title = t!("unifi-block-name", name = r.name.as_str());
        self.page(p, &title, t!("unifi-block-long"), "");
        // It may have been blocked meanwhile, or the console no longer lets Margo do it.
        if r.blocked.is_some() || !self.acts() || !self.t.steers() {
            return;
        }
        let all = [
            (Span::Hour, t!("unifi-block-hour"), "unifi-block-hour"),
            (
                Span::Tomorrow,
                t!("unifi-block-tomorrow"),
                "unifi-block-tomorrow",
            ),
            (Span::Always, t!("unifi-block-always"), "unifi-block-always"),
        ];
        let small = p.h < SMALL;
        let top = p.h
            - if small {
                WIDE
            } else {
                all.len() as f32 * (WIDE + 12.) - 12.
            };
        let room = top - 118.;
        if room >= 40. {
            let most = (room / 38.).floor() as usize;
            let area = [4., 108., p.w - 8., 38.];
            p.lines(area, t!("unifi-block-help"), 28., dim(), most.clamp(1, 5));
        }
        for (i, (span, name, key)) in all.into_iter().enumerate() {
            let i = i as f32;
            let area = if small {
                let w = (p.w - 24.) / 3.;
                [i * (w + 12.), top, w, WIDE]
            } else {
                [0., top + i * (WIDE + 12.), p.w, WIDE]
            };
            let b = Button {
                glyph: "",
                name,
                fill: Color::srgb(RED),
                key,
            };
            let (id, mac, name) = (self.item.id, r.mac.clone(), r.name.clone());
            self.button(p, area, &b, move |s| {
                act(s, |hub| {
                    hub.unifi.block(&mac, &name, span.until());
                    hub.keep_unifi();
                    hub.to_unifi(json!({"op":"block","id":mac}));
                    hub.unifi.open.insert(id, Open::Device(mac.clone()));
                })
            })
        }
    }

    /// The buttons above the list, and the list, until they are known.
    fn soon_devices(&self, p: &mut Pen) {
        if p.h < SMALL {
            return self.soon_lines(p, HEAD);
        }
        self.wait(p, |p| {
            let mut x = 0.;
            for w in [110_f32, 210., 180.] {
                p.bone([x, HEAD, w.min(p.w - x), CHIP], CHIP / 2.);
                x += w + 10.
            }
            p.rows(HEAD + CHIP + 14., &LINES)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_are_short() {
        assert_eq!(pace(84.4), "84 Mb/s");
        assert_eq!(pace(0.2), "200 kb/s");
        assert_eq!(pace(0.9999), "1 Mb/s");
        assert_eq!(pace(0.), "0 Mb/s");
        assert_eq!(amount(512_000_000), "512 MB");
        assert_eq!(amount(4_200_000_000), "4.2 GB");
    }

    #[test]
    fn tomorrow_begins_in_the_morning() {
        let at = local(Span::Tomorrow.until().unwrap());
        assert_eq!(at.format("%H:%M").to_string(), "06:00");
        assert!(at.date_naive() > Local::now().date_naive());
        assert_eq!(Span::Always.until(), None);
    }
}
