//! The whole home from Home Assistant: a tile for each thing, the rooms and the scenes. The
//! helper program does the talking; the state is in `Hub::house`.
mod one;
mod samples;
mod settings;
#[cfg(test)]
mod tests;

pub use margo_ui_kit::house::*;
pub use samples::*;
pub use settings::settings;

use super::*;
use pen::{Pen, Side};
use sheet::{Button, Front, Line, Sheet, dim, red};

/// What the widget is made for, in pixels of the display. Smaller ones shrink a little.
const BASE: [f32; 2] = [300., 200.];
/// The size that the library shows.
const USUAL: [f32; 2] = [560., 450.];
/// From this width on the scenes stand beside the tiles.
const BESIDE: f32 = 960.;
const HEAD: f32 = 84.;
const GAP: f32 = 12.;
/// The least size of a tile.
const TILE: [f32; 2] = [262., 100.];

/// One widget while it is drawn.
struct View<'a> {
    home: &'a House,
    sheet: Sheet,
    things: Vec<Thing>,
    scenes: &'a [Scene],
    /// The room it shows, or all of them.
    room: Option<&'a str>,
}

/// What stands on a tile.
struct Tile<'a> {
    glyph: &'static str,
    name: &'a str,
    about: String,
    fill: Color,
}

pub fn draw(s: &Deck, item: layout::Widget, w: f32, h: f32, preview: bool) -> El {
    let name = t!("widgets-house");
    let kind = kinds::HOUSE;
    if !preview && let Some(rest) = connections::rest(s, kind) {
        let words = ["home", name, t!("house-connect-help")];
        return connections::asleep(s, rest, words, kind, w, h);
    }
    let hidden = s.work.config(item.id).unwrap_or_default().0;
    let hub = s.links.lock().unwrap();
    let ready = hub.lamps.state == "ready" && hub.house.known();
    let sample;
    let home = if preview && !ready {
        sample = House::sample();
        &sample
    } else {
        &hub.house
    };
    if !preview && !ready {
        let notice = |text: &str, fix: bool| {
            connections::notice(s, "home", name, text, fix.then_some(kind), w, h)
        };
        return match hub.lamps.state.as_str() {
            "stopped" => connections::stopped(s, "home", name, kind, w, h),
            "setup" => notice(t!("connections-home-refused-help"), true),
            "lost" => notice(t!("connections-home-lost-help"), false),
            _ => notice(t!("common-connecting"), false),
        };
    }
    let shows = |key: &str| !hidden.split(',').any(|h| h == key);
    let mut things = home.things();
    things.retain(|t| shows(settings::key(t.sort)));
    let scenes = if shows(settings::SCENES) {
        home.scenes()
    } else {
        &[]
    };
    let room = home.room.get(&item.id).map(String::as_str);
    let v = View {
        home,
        sheet: Sheet::new(s, item.id, preview),
        // Nothing may be left in a room that somebody chose before.
        room: room.filter(|r| things.iter().any(|t| t.room.as_deref() == Some(*r))),
        things,
        scenes,
    };
    let base = if item.w == 0 { USUAL } else { BASE };
    let mut p = Pen::new(item, w, h, base, 1.);
    v.all(&mut p);
    p.done()
}

/// Asks the home for something.
fn order(s: &mut Deck, f: impl FnOnce(&mut House) -> Option<serde_json::Value>) {
    let mut hub = s.links.lock().unwrap();
    hub.busy = Some(std::time::Instant::now());
    let order = f(&mut hub.house);
    hub.to_house(order)
}

fn degrees(t: f32) -> String {
    let digits = usize::from(t.fract() != 0.);
    decimal(t, digits) + "°"
}

fn glyph(t: &Thing) -> &'static str {
    match t.sort {
        Sort::Heat => "temp",
        Sort::Lock if t.alarms() => "unlock",
        Sort::Lock => "lock",
        Sort::Cover if t.asks("open") => "door",
        Sort::Cover => "blind",
        Sort::Light => "light",
        Sort::Plug => "plug",
        Sort::Fan => "wind",
        Sort::Vacuum => "vacuum",
        Sort::Sensor => match t.class.as_str() {
            "temperature" => "temp",
            "humidity" | "moisture" => "drop",
            "door" | "window" | "garage_door" | "opening" => "door",
            "carbon_dioxide" => "wind",
            _ => "caution",
        },
    }
}

/// How something is, in a few words.
fn state(t: &Thing) -> String {
    let degree = |t: Option<f32>| t.map(degrees);
    match (t.sort, t.state.as_str()) {
        (_, "gone") => t!("house-gone").into(),
        (Sort::Heat, "off") => t!("common-off").into(),
        (Sort::Heat, _) => {
            let goal = degree(t.goal.or(t.now)).unwrap_or_else(|| t!("common-on").into());
            match t.doing.as_deref() {
                Some("heating" | "preheating") => t!("house-heating", goal = goal),
                Some("cooling") => t!("house-cooling", goal = goal),
                _ => goal,
            }
        }
        (Sort::Lock, "locked") => t!("house-locked").into(),
        (Sort::Lock, "locking") => t!("house-locking").into(),
        (Sort::Lock, "unlocking" | "opening") => t!("house-unlocking").into(),
        (Sort::Lock, "jammed") => t!("house-jammed").into(),
        (Sort::Lock, _) => t!("house-unlocked").into(),
        (_, "opening") => t!("house-opening").into(),
        (_, "closing") => t!("house-closing").into(),
        (Sort::Cover, "closed") => t!("house-closed").into(),
        (Sort::Cover, _) => match t.level {
            Some(l) if l < 100. => t!("house-part-open", level = l.round() as i64),
            _ => t!("house-open").into(),
        },
        (Sort::Vacuum, "cleaning") => t!("house-cleaning").into(),
        (Sort::Vacuum, "docked") => t!("house-docked").into(),
        (Sort::Vacuum, "returning") => t!("house-returning").into(),
        (Sort::Vacuum, "error") => t!("house-stuck").into(),
        (Sort::Vacuum, _) => t!("common-waiting").into(),
        (Sort::Sensor, state) => sensor(t, state == "on"),
        (_, "on") => t!("common-on").into(),
        _ => t!("common-off").into(),
    }
}

fn sensor(t: &Thing, on: bool) -> String {
    match (t.class.as_str(), t.now) {
        ("temperature", Some(now)) => degrees((now * 10.).round() / 10.),
        (_, Some(now)) => {
            if t.unit.as_deref() == Some("%") {
                return t!("house-percent", level = now.round() as i64);
            }
            let unit = t.unit.as_deref().unwrap_or_default();
            let number = decimal(now, 0);
            format!("{number} {unit}").trim_end().into()
        }
        ("moisture", _) if on => t!("house-wet").into(),
        ("moisture", _) => t!("house-dry").into(),
        ("smoke" | "gas", _) if on => t!("house-danger").into(),
        ("smoke" | "gas", _) => t!("house-safe").into(),
        _ if on => t!("house-open").into(),
        _ => t!("house-closed").into(),
    }
}

impl View<'_> {
    /// Opens something, or closes it again.
    fn go(&self, to: Option<Open>) -> impl Fn(&mut Deck) + use<> {
        let id = self.sheet.id;
        move |s| {
            let open = &mut s.links.lock().unwrap().house.open;
            match to.clone() {
                Some(to) => open.insert(id, to),
                None => open.remove(&id),
            };
        }
    }

    /// Shows one room, or all of them.
    fn enter(&self, room: Option<&str>) -> impl Fn(&mut Deck) + use<> {
        let (id, room) = (self.sheet.id, room.map(str::to_owned));
        move |s| {
            let home = &mut s.links.lock().unwrap().house;
            home.open.remove(&id);
            match room.clone() {
                Some(room) => home.room.insert(id, room),
                None => home.room.remove(&id),
            };
        }
    }

    /// The rooms that have something to show.
    fn rooms(&self) -> Vec<&str> {
        let used = |r: &&String| self.things.iter().any(|t| t.room.as_ref() == Some(r));
        let all = self.home.rooms().iter();
        all.filter(used).map(String::as_str).collect()
    }

    fn all(&self, p: &mut Pen) {
        let open = self.home.open.get(&self.sheet.id);
        let chosen = match open {
            Some(Open::Thing(id)) => self.things.iter().find(|t| t.id == *id),
            _ => None,
        };
        if matches!(open, Some(Open::Rooms)) {
            return self.choose(p);
        }
        if p.w < BESIDE {
            return match chosen {
                Some(thing) => self.one(p, thing),
                None => self.grid(p, self.scenes),
            };
        }
        let side = match chosen {
            Some(_) => 560.,
            None if self.scenes.is_empty() => 0.,
            None => 380.,
        };
        let left = if side > 0. { p.w - side - 36. } else { p.w };
        let mut grid = Pen::part(p, left, p.h);
        self.grid(&mut grid, &[]);
        p.add(grid.done().absolute(0., 0.));
        if side > 0. {
            let mut part = Pen::part(p, side, p.h);
            match chosen {
                Some(thing) => self.one(&mut part, thing),
                None => self.scenes(&mut part),
            }
            p.add(part.done().absolute((left + 36.) * p.u, 0.))
        }
    }

    /// The title, and the rooms where these fit beside it.
    fn head(&self, p: &mut Pen) {
        let rooms = self.rooms();
        let title = t!("widgets-house");
        if rooms.is_empty() {
            return p.fit([4., 0., p.w - 8., 68.], title, 36., ink(1.));
        }
        let named = pen::width(title, 36.) + 30.;
        let wide = |name: &str| (pen::width(name, 30.) + 48.).max(sheet::TOUCH);
        let all = std::iter::once(None).chain(rooms.iter().copied().map(Some));
        let chips: Vec<_> = all
            .map(|room| (room, room.unwrap_or(t!("house-all"))))
            .collect();
        let whole: f32 = chips.iter().map(|c| wide(c.1) + GAP).sum();
        if named + whole <= p.w {
            p.fit([4., 0., named, 68.], title, 36., ink(1.));
            let mut x = p.w - whole + GAP;
            for (room, name) in chips {
                let button = Button {
                    glyph: "",
                    name,
                    fill: if room == self.room { blue() } else { ink(0.27) },
                    key: &format!("room-{name}"),
                };
                let area = [x, 0., wide(name), sheet::TOUCH];
                self.sheet.button(p, area, &button, self.enter(room));
                x += wide(name) + GAP
            }
            return;
        }
        // Otherwise one button leads to all of them.
        let name = self.room.unwrap_or(t!("house-all"));
        let w = (pen::width(name, 30.) + 110.).min(p.w * 0.6);
        p.fit([4., 0., p.w - w - 20., 68.], title, 36., ink(1.));
        let button = Button {
            glyph: "down",
            name,
            fill: ink(0.27),
            key: "rooms",
        };
        let area = [p.w - w, 0., w, sheet::TOUCH];
        let go = self.go(Some(Open::Rooms));
        self.sheet.button(p, area, &button, go)
    }

    /// The list of rooms.
    fn choose(&self, p: &mut Pen) {
        let title = t!("house-rooms");
        self.sheet.page(p, title, "", "", self.go(None));
        let all = std::iter::once(None).chain(self.rooms().into_iter().map(Some));
        let lines: Vec<_> = all
            .map(|room| Line {
                front: Front::Tile("home", Color::srgb(sheet::BLUE)),
                name: room.unwrap_or(t!("house-all")).to_owned(),
                about: String::new(),
                end: String::new(),
                alarm: (room == self.room).then(blue),
                to: Some(room.map(str::to_owned)),
                key: format!("enter-{}", room.unwrap_or_default()),
            })
            .collect();
        let open = |room: &Option<String>| self.enter(room.as_deref());
        self.sheet.lines(p, 104., "rooms-list", &lines, open)
    }

    /// A tile for each thing, and for the scenes that have no other place.
    fn grid(&self, p: &mut Pen, scenes: &[Scene]) {
        self.head(p);
        let here = |t: &&Thing| self.room.is_none() || t.room.as_deref() == self.room;
        let things: Vec<_> = self.things.iter().filter(here).collect();
        let scenes = if self.room.is_none() { scenes } else { &[] };
        let count = things.len() + scenes.len();
        let room = p.h - HEAD;
        if count == 0 {
            let y = HEAD + (room / 2. - 60.).max(0.);
            p.middle([8., y, p.w - 16., 50.], t!("house-none"), 34., ink(1.));
            let area = [8., y + 52., p.w - 16., 70.];
            return p.middle(area, t!("house-none-help"), 27., dim());
        }
        let most = ((p.w + GAP) / (TILE[0] + GAP)).floor().max(1.) as usize;
        let rows = |across: usize| count.div_ceil(across);
        let fits = |across: &usize| rows(*across) as f32 * (TILE[1] + GAP) - GAP <= room;
        // Few things get wide tiles, but not wider than they need.
        let least = ((p.w + GAP) / (520. + GAP)).ceil().max(1.) as usize;
        let across = (least.min(most)..=most).find(fits).unwrap_or(most);
        let w = (p.w - GAP * (across - 1) as f32) / across as f32;
        let h = height(room, rows(across));
        let parts = (0..count).map(|i| {
            let x = (i % across) as f32 * (w + GAP);
            let y = (i / across) as f32 * (h + GAP);
            let face = match things.get(i) {
                Some(thing) => self.thing(p, w, h, thing),
                None => self.scene(p, w, h, &scenes[i - things.len()]),
            };
            el().absolute(x * p.u, y * p.u).child(face)
        });
        let whole = rows(across) as f32 * (h + GAP) - GAP;
        let name = format!("grid-{}", self.room.unwrap_or_default());
        self.sheet.scroll(p, [HEAD, whole], &name, parts.collect())
    }

    fn thing(&self, p: &Pen, w: f32, h: f32, t: &Thing) -> El {
        let id = &t.id;
        let about = if self.home.sure(id) {
            t!("house-tap-unlock").into()
        } else if self.home.failed(id) {
            t!("house-failed").into()
        } else {
            state(t)
        };
        let face = tile(
            p,
            [w, h],
            &Tile {
                glyph: glyph(t),
                name: &t.name,
                about,
                fill: if self.home.sure(id) || t.alarms() {
                    Color::srgb(sheet::BROWN)
                } else if t.on() {
                    blue()
                } else {
                    ink(0.27)
                },
            },
        );
        // What a touch does at once. The rest opens a page with more buttons.
        let act = match t.sort {
            Sort::Lock if t.is("locked") => "unlock",
            Sort::Lock => "lock",
            Sort::Light | Sort::Plug | Sort::Fan if t.on() => "off",
            Sort::Light | Sort::Plug | Sort::Fan => "on",
            Sort::Sensor => return face,
            _ => {
                let go = self.go(Some(Open::Thing(id.clone())));
                return self.sheet.touch(p, face, &t.name, id, go);
            }
        };
        if t.code {
            let go = self.go(Some(Open::Thing(id.clone())));
            return self.sheet.touch(p, face, &t.name, id, go);
        }
        let own = id.clone();
        let press = move |s: &mut Deck| order(s, |home| home.act(&own, act));
        self.sheet.touch(p, face, &t.name, id, press)
    }

    fn scene(&self, p: &Pen, w: f32, h: f32, scene: &Scene) -> El {
        let ran = self.home.ran(&scene.id);
        let about = if self.home.failed(&scene.id) {
            t!("house-failed")
        } else if ran {
            t!("house-started")
        } else {
            t!("house-scene")
        };
        let face = tile(
            p,
            [w, h],
            &Tile {
                glyph: if ran { "check" } else { "star" },
                name: &scene.name,
                about: about.into(),
                fill: if ran { blue() } else { ink(0.27) },
            },
        );
        let id = scene.id.clone();
        let press = move |s: &mut Deck| order(s, |home| home.play(&id));
        self.sheet.touch(p, face, &scene.name, &scene.id, press)
    }

    /// The scenes beside the tiles.
    fn scenes(&self, p: &mut Pen) {
        p.fit([4., 0., p.w - 8., 68.], t!("house-scenes"), 36., ink(1.));
        let h = height(p.h - HEAD, self.scenes.len());
        let parts = self.scenes.iter().enumerate().map(|(i, scene)| {
            let y = i as f32 * (h + GAP) * p.u;
            el().absolute(0., y).child(self.scene(p, p.w, h, scene))
        });
        let whole = self.scenes.len() as f32 * (h + GAP) - GAP;
        self.sheet
            .scroll(p, [HEAD, whole], "scenes", parts.collect())
    }
}

/// How high tiles are. When not all fit, half a one shows that there are more.
fn height(room: f32, rows: usize) -> f32 {
    let step = TILE[1] + GAP;
    if rows as f32 * step - GAP <= room {
        return ((room + GAP) / rows.max(1) as f32 - GAP).clamp(TILE[1], 150.);
    }
    let shown = (room / step).floor().max(1.) + 0.5;
    (room / shown - GAP).max(sheet::TOUCH / 0.85)
}

fn tile(p: &Pen, [w, h]: [f32; 2], t: &Tile) -> El {
    let mut face = Pen::part(p, w, h);
    let c = themes::over(t.fill);
    face.symbol([20., (h - 44.) / 2.], 44., t.glyph, c);
    let area = |y, high| [80., y, w - 94., high];
    line(&mut face, area(h / 2. - 39., 40.), t.name, 29., c);
    line(
        &mut face,
        area(h / 2. + 1., 34.),
        &t.about,
        25.,
        c.alpha(0.9),
    );
    face.done().radius(26. * p.u).fill(t.fill)
}

/// Text on a tile. It gets smaller, and only then fades out at its end.
fn line(p: &mut Pen, area: [f32; 4], text: &str, size: f32, c: Color) {
    let part = (area[2] / pen::width(text, size)).clamp(0.72, 1.);
    let font = studio::font(size * part * p.u, 600.);
    let text = rune::text(text.to_string()).font(font).color(c);
    p.place(area, Side::Left, text.max_w(area[2] * p.u).truncate_fade())
}
