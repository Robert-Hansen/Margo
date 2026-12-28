//! The OBS and smart light widgets. The engine does the talking; the state here is
//! shared by the settings window and the touch display.
pub use margo_ui_calls::links::*;

use attempt::Fault;

use super::*;
use serde_json::json;
use used::{Service, Used};

const TOUCH: f32 = 68.;

/// Which of the two something on the screens needs.
fn wanted(s: &Deck) -> [bool; 2] {
    let mut need = [false, scenes::uses_lights(s)];
    let house = s.links.lock().unwrap().used.on(Service::Home);
    for r in s.layouts.iter().flatten() {
        need[0] |= r.kind == OBS || folder::mentions(s, r, "\"Obs");
        need[1] |= r.kind == LIGHTS || folder::mentions(s, r, "\"Lights");
        need[1] |= house && r.kind == kinds::HOUSE;
    }
    need
}

/// Who should connect now: OBS, the lights and Discord. Only what the person added may, and
/// only while something needs it, or while its page is `open` to show how it does.
pub fn needs(s: &Deck, open: bool) -> [bool; 3] {
    if s.access.viewer {
        return [false; 3];
    }
    let [obs, lights] = wanted(s);
    let discord = voice::wanted(s);
    let hub = s.links.lock().unwrap();
    let tried = hub.trying();
    // Discord has to be there to be forgotten.
    let leaves = hub.forget_discord
        || hub.leaves(|s| s == Service::Discord) && !hub.used.has(Service::Discord);
    [
        hub.used.on(Service::Obs) && (obs || open) || tried == Some(Service::Obs),
        hub.used.lights_on() && (lights || open) || tried.is_some_and(Service::lights),
        hub.used.on(Service::Discord) && (discord || open)
            || tried == Some(Service::Discord)
            || leaves,
    ]
}

/// Whether somebody sees OBS and the lights now.
fn in_view(s: &Deck) -> [bool; 2] {
    // This page and the rules show how they are.
    if matches!(s.panel, CONNECTIONS | PROFILES) {
        return [true; 2];
    }
    let mut seen = [false; 2];
    if s.active && !s.strip.still() {
        for r in s
            .layouts
            .get(s.page)
            .into_iter()
            .flat_map(|page| layout::seen(page))
        {
            seen[0] |= r.kind == OBS || folder::mentions(s, r, "\"Obs");
            seen[1] |= matches!(r.kind, LIGHTS | kinds::HOUSE);
            seen[1] |= folder::mentions(s, r, "\"Lights")
        }
    }
    seen
}

/// Whether the rest of the house has to be read, because somebody sees it.
fn in_house(s: &Deck) -> bool {
    let page = s.layouts.get(s.page);
    let here = page.is_some_and(|page| layout::seen(page).any(|r| r.kind == kinds::HOUSE));
    // The settings of a rule show the scenes to choose from.
    s.active && !s.strip.still() && here || s.panel == PROFILES && s.scenes.open.is_some()
}

/// What the widgets need of Twitch. None when it should not connect. While it moves, only
/// what is in view counts, except for events, which would miss something, and chats, which may
/// go on for a while or always.
pub fn streams(s: &Deck, open: bool) -> Option<twitch::Wants> {
    if s.access.viewer || !s.links.lock().unwrap().used.on(Service::Twitch) {
        return None;
    }
    let choosing = s.links.lock().unwrap().twitch.choosing;
    let mut wants = twitch::Wants::default();
    let mut any = false;
    for (page, widgets) in s.layouts.iter().enumerate() {
        for r in widgets.iter().filter(|r| kinds::is_twitch(r.kind)) {
            any = true;
            let here = page == s.page && !r.stack.behind;
            let name = || s.work.config(r.id).unwrap_or_default().0;
            match r.kind {
                kinds::TWITCH_LIVE => wants.live |= here,
                kinds::TWITCH_CHAT => {
                    wants.live |= here && choosing == Some(r.id);
                    let chat = twitch::Kept::read(&name());
                    let visible = here && !s.strip.still();
                    if s.links.lock().unwrap().follows(&chat, visible) {
                        wants.chats.push(chat.channel)
                    }
                }
                kinds::TWITCH_CHANNEL if here && !name().is_empty() => wants.ones.push(name()),
                kinds::TWITCH_STREAM => wants.mine = true,
                kinds::TWITCH_EVENTS => wants.events = true,
                kinds::TWITCH_ASK => wants.ask = true,
                kinds::TWITCH_ADS => wants.ads |= here,
                kinds::TWITCH_RAID if here => {
                    wants.live = true;
                    wants.mine = true
                }
                _ => {}
            }
        }
    }
    for names in [&mut wants.chats, &mut wants.ones] {
        names.sort();
        names.dedup()
    }
    (any && s.active || open).then_some(wants)
}

/// How many pictures of cameras a widget shows now. A little more than needed does no harm.
fn pictures(r: layout::Widget, cameras: usize, rings: bool) -> usize {
    // Small widgets are drawn a little smaller than they are.
    let [w, h] = r.size().map(|v| v / 0.85);
    let grid = |w, h| -> usize { unifi::grid(w, h, cameras).into_iter().product() };
    match r.kind {
        kinds::UNIFI_CAMERAS => grid(w, h).max(grid(w * 0.85, h * 0.85)),
        // A small doorbell shows the last ring instead.
        kinds::UNIFI_BELL => usize::from(!rings || w >= 640. && h >= 430.),
        _ => 0,
    }
}

/// What the widgets need of the console at home. None when it should not connect.
pub fn home(s: &Deck, open: bool) -> Option<unifi::Wants> {
    let hub = s.links.lock().unwrap();
    if s.access.viewer || !hub.used.on(Service::Unifi) {
        return None;
    }
    let mut wants = unifi::Wants::default();
    // Whoever is blocked for a while is allowed again, even when no widget shows it.
    wants.blocked = !hub.unifi.kept.blocks.is_empty();
    let mut any = wants.blocked;
    for (page, widgets) in s.layouts.iter().enumerate() {
        for r in widgets.iter().filter(|r| kinds::is_unifi(r.kind)) {
            any = true;
            let chosen = s.work.config(r.id).unwrap_or_default().0;
            let cameras = hub.unifi.cameras.as_ref().map_or(0, Vec::len);
            let look = console::Look {
                kind: r.kind,
                id: r.id,
                chosen: &chosen,
                here: page == s.page && !r.stack.behind,
                pictures: pictures(*r, cameras, !hub.unifi.rings.is_empty()),
            };
            hub.wish(&mut wants, &look)
        }
    }
    let asked = s.scenes.wants_people();
    if asked {
        let look = console::Look {
            kind: kinds::UNIFI_HOME,
            id: 0,
            chosen: "",
            here: false,
            pictures: 0,
        };
        hub.wish(&mut wants, &look)
    }
    for ids in [&mut wants.ports, &mut wants.stills] {
        ids.sort();
        ids.dedup()
    }
    (any && s.active || asked || open).then_some(wants)
}

/// The list for somebody who had connections before there was one: what has an address or is
/// needed by a screen of any profile goes on working.
pub fn before(s: &Deck, obs: &str) -> Used {
    let others: Vec<Deck> = s
        .profiles
        .ids()
        .filter(|id| *id != s.profile && profiles::file(*id, "layout.bin").exists())
        .map(init_profile)
        .collect();
    let any = |f: fn(&Deck) -> bool| f(s) || others.iter().any(f);
    let mut found = Vec::new();
    if any(voice::wanted) {
        found.push(Service::Discord)
    }
    if !obs.is_empty() {
        found.push(Service::Obs)
    }
    if !s.work.calendar().is_empty() {
        found.push(Service::Calendar)
    }
    Used::first(&found, any(|s| wanted(s)[1]))
}

fn load(s: &Deck) {
    let obs = saved("obs").unwrap_or_default();
    let used = Used::load().unwrap_or_else(|| {
        let used = before(s, &obs);
        if !s.access.viewer {
            used.save();
        }
        used
    });
    let mut hub = s.links.lock().unwrap();
    hub.calendar = saved("calendar").unwrap_or_default();
    hub.host = obs;
    hub.used = used;
    hub.recall_unifi();
    hub.loaded = true
}

/// Runs once a second on the controller. `visible` is whether its window is on screen.
pub fn watch(s: &Deck, visible: bool) {
    if !voice::preview() && !s.links.lock().unwrap().loaded {
        load(s)
    }
    let page = s.panel == CONNECTIONS;
    if !page {
        s.links.lock().unwrap().leave()
    }
    let [obs, lights, discord] = needs(s, page && visible);
    let streams = streams(s, page && visible);
    let home = home(s, page && visible);
    let (in_house, in_view) = (in_house(s), in_view(s));
    let mut hub = s.links.lock().unwrap();
    // Only the overlay talks to them.
    let far = matches!(hub.trying(), Some(Service::Discord | Service::Music));
    if far && !s.active {
        hub.fail(Fault::Overlay)
    }
    hub.voice = discord;
    hub.streams = streams;
    hub.home = home;
    hub.in_house = in_house;
    hub.in_view = in_view;
    hub.unifi.fahrenheit = s.options.fahrenheit;
    hub.prepare([obs, lights]);
    hub.tick();
    if !hub.loaded {
        return;
    }
    let address = if hub.used.on(Service::Calendar) {
        hub.calendar.clone()
    } else {
        String::new()
    };
    drop(hub);
    if s.work.calendar() != address {
        s.work.set_calendar(&address);
        s.work.tick(&s.layouts, s.scenes.wants_meetings())
    }
}

/// How soon the display should look again after a button was pressed.
pub fn frame_delay(s: &Deck) -> u8 {
    let hub = s.links.lock().unwrap();
    let busy = hub
        .busy
        .is_some_and(|at| at.elapsed() < Duration::from_secs(4));
    if hub.engine.is_some() && busy { 100 } else { 0 }
}

fn red() -> Color {
    oklcha(0.52, 0.19, 25., 1.)
}

fn act(s: &Deck, f: impl Fn(&mut Hub)) {
    f(&mut s.links.lock().unwrap())
}

fn button(
    glyph: &str,
    name: &str,
    w: f32,
    u: f32,
    fill: Color,
    f: impl Fn(&mut Hub) + 'static,
) -> El {
    // Beside the symbol only where the name has room.
    let wide = rune_text::measure(name, &[], studio::font(20. * u, 600.), None).0;
    let narrow = !glyph.is_empty() && (w <= 124. * u || wide > w - 57. * u);
    let mut face = if narrow {
        col().gap(3. * u)
    } else {
        row().gap(9. * u)
    }
    .size(w, TOUCH * u)
    .center()
    .radius(16. * u)
    .fill(fill)
    .label(name.to_string());
    if !glyph.is_empty() {
        face = face.child(icons::symbol(glyph, 27. * u, themes::over(fill)))
    }
    let (size, taken) = match (narrow, glyph.is_empty()) {
        (true, _) => (16., 8.),
        (_, true) => (20., 20.),
        _ => (20., 56.),
    };
    face = face.child(fitted(name, size * u, w - taken * u, themes::over(fill)));
    gesture(face, u, move |s| act(s, &f))
}

pub fn time(ms: f64) -> String {
    let s = (ms / 1000.) as u64;
    if s >= 3600 {
        format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60)
    } else {
        format!("{:02}:{:02}", s / 60, s % 60)
    }
}

pub fn draw(s: &Deck, kind: usize, w: f32, h: f32, preview: bool) -> El {
    if !preview && let Some(rest) = connections::rest(s, kind) {
        let (glyph, name, help) = if kind == OBS {
            ("record", "OBS", t!("obs-connect-help"))
        } else {
            ("sun", t!("lights-title"), t!("lights-connect-help"))
        };
        return connections::asleep(s, rest, [glyph, name, help], kind, w, h);
    }
    let hub = s.links.lock().unwrap();
    let sample;
    let state = if kind == OBS {
        &hub.studio.state
    } else {
        &hub.lamps.state
    };
    let hub = if preview && state != "ready" {
        sample = Hub::sample();
        &sample
    } else {
        &*hub
    };
    if kind == OBS {
        obs(s, hub, w, h)
    } else {
        lights(s, hub, w, h)
    }
}

fn obs(s: &Deck, hub: &Hub, w: f32, h: f32) -> El {
    let u = (w / 320.).min(h / 240.);
    let m = &hub.studio;
    if m.state == "stopped" {
        return connections::stopped(s, "record", "OBS", OBS, w, h);
    }
    let text = match m.state.as_str() {
        "ready" => "",
        "setup" => t!("obs-connect-help"),
        "password" => t!("obs-enter-password"),
        "closed" => t!("obs-open-help"),
        _ => t!("common-connecting"),
    };
    if !text.is_empty() {
        let known = m.state.is_empty();
        return connections::notice(s, "record", "OBS", text, (!known).then_some(OBS), w, h);
    }
    let (inner, gap) = (w - 28. * u, 8. * u);
    let tall = h - 18. * u;
    let state = |name: &str, o: &Output| {
        o.on.then(|| {
            let what = if o.paused { t!("common-paused") } else { name };
            format!("{what} {}", time(o.ms))
        })
    };
    let busy: Vec<_> = [
        state(t!("obs-recording"), &m.record),
        state(t!("screens-live"), &m.stream),
    ]
    .into_iter()
    .flatten()
    .collect();
    let lost = if m.stream.on && m.stream.frames > 0. {
        m.stream.dropped / m.stream.frames * 100.
    } else {
        0.
    };
    let sub = match &hub.note {
        Some(n) => n.1.clone(),
        None if lost >= 1. => t!("obs-frames-lost", lost = decimal(lost, 0)),
        None => m.scene.clone().unwrap_or_default(),
    };
    let room = inner - 40. * u;
    let head = row()
        .size(inner, 46. * u)
        .center_y()
        .gap(12. * u)
        .child(
            el().size(20. * u, 20. * u)
                .radius(10. * u)
                .fill(if busy.is_empty() { ink(0.45) } else { red() }),
        )
        .child(
            col()
                .child(
                    label(
                        if busy.is_empty() {
                            t!("obs-ready").into()
                        } else {
                            busy.join("  ·  ")
                        },
                        22. * u,
                        ink(1.),
                    )
                    .max_w(room)
                    .truncate_fade(),
                )
                .child(label(sub, 16. * u, ink(0.78)).max_w(room).truncate_fade()),
        );
    let pause = m.record.on && inner >= 380. * u;
    let count = 2 + usize::from(pause) + usize::from(m.mic.is_some());
    let bw = (inner - gap * (count - 1) as f32) / count as f32;
    let fill = |on| if on { red() } else { ink(0.32) };
    let mut buttons = row().gap(gap).child(
        button(
            if m.record.on { "maximize" } else { "record" },
            if m.record.on {
                t!("common-stop")
            } else {
                t!("obs-record")
            },
            bw,
            u,
            fill(m.record.on),
            |hub| {
                let _ = hub.order(Order::Record);
            },
        )
        .key("obs-record"),
    );
    if pause {
        buttons = buttons.child(
            button(
                if m.record.paused { "play" } else { "pause" },
                if m.record.paused {
                    t!("common-resume")
                } else {
                    t!("common-pause")
                },
                bw,
                u,
                ink(0.32),
                |hub| hub.send(json!({"to":"obs","op":"pause"})),
            )
            .key("obs-pause"),
        )
    }
    let name = match (hub.sure.is_some(), m.stream.on) {
        (true, _) => t!("common-tap-again"),
        (_, true) => t!("obs-end"),
        _ => t!("obs-stream"),
    };
    buttons = buttons.child(
        button(
            "radio",
            name,
            bw,
            u,
            if hub.sure.is_some() {
                blue()
            } else {
                fill(m.stream.on)
            },
            Hub::stream,
        )
        .key("obs-stream"),
    );
    if let Some(muted) = m.mic {
        buttons = buttons.child(
            button(
                if muted { "mic-off" } else { "mic" },
                if muted {
                    t!("mixer-unmute")
                } else {
                    t!("mixer-mute")
                },
                bw,
                u,
                fill(muted),
                |hub| {
                    let _ = hub.order(Order::Mic);
                },
            )
            .key("obs-mic"),
        )
    }
    let space = tall - (46. + TOUCH) * u - 2. * gap;
    let across = ((inner + gap) / (150. * u)).floor().clamp(1., 6.) as usize;
    let wide = (inner - gap * (across - 1) as f32) / across as f32;
    let whole = m.scenes.len().div_ceil(across) as f32 * (TOUCH * u + gap) - gap;
    let mut list = col().size(inner, whole.max(0.)).gap(gap);
    for line in m.scenes.chunks(across) {
        let mut r = row().gap(gap);
        for name in line {
            let on = Some(name) == m.scene.as_ref();
            let to = name.clone();
            r = r.child(
                button(
                    "",
                    name,
                    wide,
                    u,
                    if on { blue() } else { ink(0.27) },
                    move |hub| {
                        let _ = hub.order(Order::Scene(&to));
                    },
                )
                .key(format!("obs-scene-{name}")),
            )
        }
        list = list.child(r)
    }
    let list = voice::scrolled("obs-scenes", list, [inner, space], whole);
    col().size(w, h).center().child(
        col()
            .size(inner, tall)
            .gap(gap)
            .child(head)
            .child(buttons)
            .child(list),
    )
}

fn lights(s: &Deck, hub: &Hub, w: f32, h: f32) -> El {
    let m = &hub.lamps;
    if m.state == "stopped" {
        let locked = m.why == id!("player-lights-locked");
        let page = if locked {
            connections::locked
        } else {
            connections::stopped
        };
        return page(s, "sun", t!("lights-title"), LIGHTS, w, h);
    }
    let text = match m.state.as_str() {
        "ready" if m.rows.is_empty() => t!("lights-none"),
        "ready" => "",
        "setup" => t!("lights-connect-help"),
        "press" | "search" | "lost" => &m.note,
        _ => t!("common-connecting"),
    };
    if !text.is_empty() {
        let ask = matches!(m.state.as_str(), "setup" | "lost");
        return connections::notice(
            s,
            "sun",
            t!("lights-title"),
            text,
            ask.then_some(LIGHTS),
            w,
            h,
        );
    }
    if m.away {
        connections::silent(w, h, |h| lamps(hub, w, h))
    } else {
        lamps(hub, w, h)
    }
}

fn lamps(hub: &Hub, w: f32, h: f32) -> El {
    let u = (w / 320.).min(h / 240.);
    let m = &hub.lamps;
    let (inner, gap) = (w - 28. * u, 8. * u);
    let tall = h - 12. * u;
    let across = ((inner + gap) / (290. * u)).floor().clamp(1., 4.) as usize;
    let down = ((tall - TOUCH * u + 1.) / (TOUCH * u + gap))
        .floor()
        .max(1.) as usize;
    let fits = across * down;
    let pages = m.rows.len().div_ceil(fits);
    let page = hub.page % pages;
    let lamp = |l: &&Lamp| l.on && !l.room && !l.plug;
    let lit = m.rows.iter().filter(lamp).count();
    let status = match &hub.note {
        Some(n) => n.1.clone(),
        None if lit == 0 && !hub.lit() => t!("lights-none-on").into(),
        None if lit == 0 => t!("common-on").into(),
        None => t!("lights-lit", lit = lit),
    };
    let mut head = row().size(inner, TOUCH * u).center_y().gap(gap).child(
        col()
            .grow(1.)
            .min_w(0.)
            .child(label(t!("lights-title"), 22. * u, ink(1.)))
            .child(
                label(status, 16. * u, ink(0.78))
                    .max_w(inner - 196. * u)
                    .truncate_fade(),
            ),
    );
    let on = hub.lit();
    head = head.child(
        button(
            "",
            if on {
                t!("lights-all-off")
            } else {
                t!("lights-all-on")
            },
            104. * u,
            u,
            ink(0.32),
            move |hub| {
                let _ = hub.all(!on, None);
            },
        )
        .key("lights-all"),
    );
    if pages > 1 {
        head = head.child(
            button("right", t!("common-more"), TOUCH * u, u, ink(0.32), |hub| {
                hub.page += 1
            })
            .key("lights-more"),
        )
    }
    let wide = (inner - gap * (across - 1) as f32) / across as f32;
    let mut list = col().gap(gap);
    for line in m.rows[page * fits..m.rows.len().min((page + 1) * fits)].chunks(across) {
        let mut r = row().gap(gap);
        for lamp in line {
            r = r.child(slider(hub, lamp, wide, u))
        }
        list = list.child(r)
    }
    col()
        .size(w, h)
        .center()
        .child(col().size(inner, tall).gap(gap).child(head).child(list))
}

/// A tap switches the light, a drag sets its brightness.
fn slider(hub: &Hub, lamp: &Lamp, w: f32, u: f32) -> El {
    let h = TOUCH * u;
    let held = hub.drag.as_ref().filter(|d| d.0 == lamp.id).map(|d| d.1);
    let on = lamp.on || held.is_some();
    let level = held.or(lamp.level);
    let part = if on { level.unwrap_or(100.) / 100. } else { 0. };
    let value = match level {
        _ if !on => t!("common-off").into(),
        Some(l) => format!("{l:.0}%"),
        None => t!("common-on").into(),
    };
    let (id, was, dims) = (lamp.id.clone(), lamp.on, lamp.level.is_some());
    let name = format!("{}, {value}", lamp.name);
    let bubble = held.map(|l| {
        let key = format!("light-{}", lamp.id);
        flair::bubble(&key, w * l / 100., w, format!("{l:.0}%"), u * 0.8)
    });
    let face = el()
        .size(w, h)
        .clip_rounded(16. * u)
        .fill(ink(0.27))
        .child(
            el().absolute(0., 0.)
                .size(w * part, h)
                .fill(oklcha(0.6, 0.12, 75., 1.)),
        )
        .child(
            row()
                .absolute(0., 0.)
                .size(w, h)
                .px(18. * u)
                .center_y()
                .gap(12. * u)
                .child(icons::symbol(
                    match lamp {
                        l if l.room => "home",
                        l if l.plug => "plug",
                        _ => "sun",
                    },
                    26. * u,
                    ink(1.),
                ))
                .child(
                    label(&lamp.name, 20. * u, ink(1.))
                        .max_w(w - 146. * u)
                        .truncate_fade(),
                )
                .child(el().grow(1.))
                .child(label(value, 18. * u, ink(0.94))),
        );
    el().key(format!("light-{}", lamp.id))
        .size(w, h)
        .radius(16. * u)
        .role("button")
        .label(name)
        .child(face)
        .children(bubble)
        .cursor(rune::Cursor::Pointer)
        .feedback()
        .on_drag(move |s: &mut Deck, d, tx| {
            tx.instant();
            let up = matches!(d.phase, rune::Phase::Up);
            act(s, |hub| {
                if d.cancelled || d.escaped {
                    hub.drag = None;
                } else if hub.drag.is_none() && d.dx.abs() < 10. * u {
                    if up {
                        hub.lamp(&id, !was, None)
                    }
                } else if dims {
                    flair::drag(&format!("light-{id}"), d.velocity[0], w);
                    hub.dragged(&id, d.x / w * 100., up)
                }
            })
        })
        .touch_drag_axis(true)
}

pub fn scene(s: &mut Deck) {
    *s.links.lock().unwrap() = Hub::sample();
    s.layouts[0] = [
        (OBS, 0, 0, 8, 5),
        (OBS, 8, 0, 14, 7),
        (OBS, 0, 7, 6, 4),
        (LIGHTS, 24, 0, 8, 5),
        (LIGHTS, 32, 0, 14, 7),
        (LIGHTS, 24, 7, 6, 4),
        (battery::KIND, 32, 7, 10, 5),
        (battery::KIND, 42, 7, 6, 4),
    ]
    .map(|(kind, x, y, w, h)| layout::placed(kind, x, y, w, h))
    .into();
}

pub fn setup_scene(s: &mut Deck, kind: usize) {
    s.layouts[0] = vec![layout::placed(kind, 0, 0, 10, 6)];
    s.panel = 2;
    s.page = 0;
    unset(s);
    layout::select(s, 0)
}

/// Nothing is connected yet.
pub fn unset(s: &Deck) {
    let mut hub = s.links.lock().unwrap();
    hub.studio.state = "setup".into();
    hub.lamps.state = "setup".into()
}

pub fn unset_scene(s: &mut Deck) {
    scene(s);
    *s.links.lock().unwrap() = Hub::default();
    unset(s);
    s.layouts[0].truncate(6);
    s.layouts[0].push(layout::placed(calendar::KIND, 32, 7, 10, 5));
    s.layouts[0].push(layout::placed(calendar::KIND, 42, 7, 6, 4))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    #[test]
    fn follows_the_engine() {
        let mut hub = Hub::default();
        assert!(hub.order(Order::Record).is_err() && hub.all(true, None).is_err());
        hub.receive(&json!({"obs":{"state":"ready","scenes":["A"],"scene":"A","record":{},"stream":{"on":true,"ms":61000},"mic":true}}));
        // Something unexpected keeps what was known.
        hub.receive(&json!({"obs":{"state":"ready","stream":{"ms":null}}}));
        assert!(hub.studio.stream.on && hub.order(Order::Mic).is_ok());
        assert_eq!(time(hub.studio.stream.ms), "01:01");
        hub.receive(&json!({"lights":{"state":"ready","rows":[{"id":"l1","name":"Desk","room":false,"on":true,"level":50.0}]}}));
        hub.receive(&json!({"lights":{"state":"lost","note":"Cannot reach your lights"}}));
        assert!(hub.lights_ready() && hub.lamps.away);
        hub.dragged("l1", 30.4, true);
        assert_eq!(hub.lamps.rows[0].level, Some(30.));
        hub.all(false, None).unwrap();
        assert!(!hub.lit());
        hub.receive(&Value::Null);
        assert!(!hub.lights_ready());
    }

    #[test]
    fn what_nobody_sees_is_read_less() {
        let mut s = init();
        s.active = true;
        s.layouts[0] = vec![layout::placed(OBS, 0, 0, 8, 5)];
        s.layouts.push(vec![layout::placed(LIGHTS, 0, 0, 8, 5)]);
        s.page = 0;
        assert_eq!(in_view(&s), [true, false]);
        s.page = s.layouts.len() - 1;
        assert_eq!(in_view(&s), [false, true]);
        s.active = false;
        assert_eq!(in_view(&s), [false; 2]);
        s.panel = CONNECTIONS;
        assert_eq!(in_view(&s), [true; 2]);
    }

    #[test]
    fn every_scene_and_lamp_can_be_reached() {
        for away in [false, true] {
            let mut s = init();
            let mut hub = Hub::sample();
            hub.studio.scenes = (0..40).map(|i| format!("Scene {i}")).collect();
            hub.lamps.away = away;
            *s.links.lock().unwrap() = hub;
            for (w, h) in [(6, 4), (8, 5), (14, 7)] {
                s.layouts[0] = [(OBS, 0), (LIGHTS, 20)]
                    .map(|(kind, x)| layout::placed(kind, x, 0, w, h))
                    .into();
                let [w, h] = s.layouts[0][0].size();
                let _ = draw(&s, OBS, w, h, false);
                let _ = draw(&s, LIGHTS, w, h, false);
            }
        }
    }

    #[test]
    fn widgets_say_what_they_need() {
        let mut s = init();
        s.links.lock().unwrap().used.add(Service::Twitch);
        let place = |kind, x| layout::placed(kind, x, 0, 12, 12);
        s.layouts[0] = vec![
            place(kinds::TWITCH_LIVE, 0),
            place(kinds::TWITCH_CHAT, 12),
            place(kinds::TWITCH_CHANNEL, 24),
            // Nobody was chosen for this one.
            place(kinds::TWITCH_CHANNEL, 36),
        ];
        s.work.set(s.layouts[0][1].id, "bramble".into(), 0);
        s.work.set(s.layouts[0][2].id, "nova".into(), 0);
        s.active = true;
        let wants = streams(&s, false).unwrap();
        assert!(wants.live && !wants.mine && !wants.ads);
        assert_eq!(wants.chats, ["bramble"]);
        assert_eq!(wants.ones, ["nova"]);
        // A chat needs the list only while somebody chooses from it.
        s.layouts[0].remove(0);
        assert!(!streams(&s, false).unwrap().live);
        s.links.lock().unwrap().twitch.choosing = Some(s.layouts[0][0].id);
        assert!(streams(&s, false).unwrap().live);
        // Another screen needs no list, but its chat goes on.
        s.page = 1;
        let away = streams(&s, false).unwrap();
        assert!(!away.live && away.ones.is_empty() && away.chats == ["bramble"]);
        s.active = false;
        assert!(streams(&s, false).is_none());
        s.links.lock().unwrap().used.remove(Service::Twitch);
        s.active = true;
        assert!(streams(&s, true).is_none());
    }

    #[test]
    fn a_chat_out_of_view_pauses_unless_it_should_go_on() {
        let mut s = init();
        s.links.lock().unwrap().used.add(Service::Twitch);
        s.active = true;
        s.layouts[0] = vec![
            layout::placed(kinds::TWITCH_CHAT, 0, 0, 12, 12),
            layout::placed(kinds::TWITCH_CHAT, 12, 0, 12, 12),
        ];
        let set = |s: &Deck, n: usize, channel: &str, goes_on| {
            let mut kept = twitch::Kept::read(channel);
            kept.goes_on = goes_on;
            s.work.set(s.layouts[0][n].id, kept.saved(), 0)
        };
        let chats = |s: &Deck| streams(s, false).unwrap().chats;
        let long_ago = |s: &Deck| {
            for at in s.links.lock().unwrap().seen.values_mut() {
                *at = at.checked_sub(AWAY).unwrap()
            }
        };
        set(&s, 0, "nova", None);
        // The person's own.
        set(&s, 1, "", None);
        assert_eq!(chats(&s), ["", "nova"]);
        // In view it never ends.
        long_ago(&s);
        assert_eq!(chats(&s), ["", "nova"]);
        s.page = 1;
        assert_eq!(chats(&s), ["", "nova"]);
        long_ago(&s);
        assert_eq!(chats(&s), [""]);
        // It comes back with its screen, and then has its time again.
        s.page = 0;
        assert_eq!(chats(&s), ["", "nova"]);
        s.page = 1;
        assert_eq!(chats(&s), ["", "nova"]);
        // Nobody sees it behind a screensaver either.
        s.page = 0;
        (s.strip.dim, s.strip.clock) = (true, true);
        long_ago(&s);
        assert_eq!(chats(&s), [""]);
        // What the person chose counts more.
        set(&s, 0, "nova", Some(true));
        set(&s, 1, "", Some(false));
        assert_eq!(chats(&s), ["nova"]);
        // One widget is enough for a chat to go on.
        set(&s, 1, "nova", Some(false));
        assert_eq!(chats(&s), ["nova"]);
    }

    #[test]
    fn a_home_is_only_read_as_far_as_it_is_shown() {
        let mut s = init();
        *s.links.lock().unwrap() = Hub::sample();
        s.links.lock().unwrap().used.add(Service::Unifi);
        s.layouts[0] = vec![
            layout::placed(kinds::UNIFI_PORTS, 0, 0, 12, 6),
            layout::placed(kinds::UNIFI_CAMERAS, 12, 0, 12, 12),
            layout::placed(kinds::UNIFI_BELL, 24, 0, 8, 5),
        ];
        s.active = true;
        let all = home(&s, false).unwrap();
        assert_eq!(all.ports, ["switch"]);
        assert_eq!(all.stills, ["driveway", "front", "garage", "garden"]);
        assert!(all.events && !all.flow && all.wifi.is_none());
        // Another camera is not needed while one fills the widget.
        let id = s.layouts[0][1].id;
        let one = unifi::Open::Camera("garden".into());
        s.links.lock().unwrap().unifi.open.insert(id, one);
        assert_eq!(home(&s, false).unwrap().stills, ["garden"]);
        // Somebody may ring while another screen is open.
        s.page = 1;
        let away = home(&s, false).unwrap();
        assert!(away.events && away.stills.is_empty() && away.ports.is_empty());
        s.active = false;
        assert!(home(&s, false).is_none() && home(&s, true).is_some());
        s.access.viewer = true;
        assert!(home(&s, true).is_none());
    }
}
