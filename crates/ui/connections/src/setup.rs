//! The page of one service: connects it, changes it and removes it.
use super::*;
use attempt::{Fields, Step};
use margo_connections_base::{Field, Problem};
use std::sync::mpsc;
use used::Used;

/// The service that has to go for this one, as Margo has one light system at a time.
pub fn replaced(used: &Used, service: Service) -> Option<&'static dyn Connection> {
    let mut lights = ALL.iter().filter(|c| c.service().lights());
    let other = lights.find(|c| c.service() != service && used.has(c.service()))?;
    service.lights().then_some(*other)
}

/// The fields that must not stay empty have something in them. A saved password counts.
fn filled(s: &Deck, c: &dyn Connection, used: bool) -> bool {
    let has = |field: Option<Field>, text: &rune::TextEdit| {
        field.is_none_or(|f| f.optional || !text.text.trim().is_empty())
    };
    has(c.address(), &s.link_form.address) && (used || has(c.secret(), &s.link_form.secret))
}

pub fn connect(s: &mut Deck, service: Service) {
    let c = of(service);
    let used = s.links.lock().unwrap().used.has(service);
    if s.access.viewer || !filled(s, c, used) {
        return;
    }
    let fields = Fields {
        address: s.link_form.address.text.clone(),
        secret: s.link_form.secret.text.clone(),
    };
    let link = fields.address.trim().to_owned();
    let begun = if c.far() && !s.active {
        Err(Fault::Overlay)
    } else if service == Service::Calendar && !work::valid_calendar(&link) {
        Err(Fault::Link)
    } else {
        s.links.lock().unwrap().attempt(service, fields)
    };
    s.link_form.fault = begun.err();
    if s.link_form.fault.is_some() {
        return;
    }
    access::audit(s, "connect service", c.name());
    match service {
        Service::Calendar => read(s, link),
        Service::Music => open_music(s),
        _ => {}
    }
}

/// Reads a calendar once, to see whether the link leads to one.
fn read(s: &Deck, link: String) {
    let (done, wait) = mpsc::channel();
    s.links.lock().unwrap().await_calendar(wait);
    // Tests stay away from the network.
    if voice::preview() {
        return;
    }
    let started = std::thread::Builder::new()
        .name("calendar-check".into())
        .spawn(move || {
            let answer = match work::fetch(calendar::KIND, &link) {
                Ok(_) => Ok(()),
                Err(why) if why == t!("feeds-no-calendar") => Err(Fault::NotCalendar),
                Err(_) => Err(Fault::Lost),
            };
            // Nobody waits any more after Cancel.
            let _ = done.send(answer);
        });
    if started.is_err() {
        s.links.lock().unwrap().fail(Fault::Lost)
    }
}

/// How many widgets and scenes use a service.
pub fn uses(s: &Deck, service: Service) -> (usize, usize) {
    let (kind, action) = match service {
        Service::Obs => (margo_ui_profiles::links::OBS, "\"Obs"),
        Service::Hue | Service::Home => (margo_ui_profiles::links::LIGHTS, "\"Lights"),
        Service::Discord => (voice::KIND, "\"Discord"),
        Service::Calendar => (calendar::KIND, ""),
        Service::Music => (ytm::KIND, ""),
        Service::Twitch => (kinds::TWITCH_LIVE, ""),
        Service::Unifi => (kinds::UNIFI_INTERNET, ""),
    };
    let uses = |r: &&layout::Widget| {
        r.kind == kind
            || service == Service::Twitch && kinds::is_twitch(r.kind)
            || service == Service::Unifi && kinds::is_unifi(r.kind)
            || !action.is_empty() && folder::mentions(s, r, action)
    };
    let widgets = s.layouts.iter().flatten().filter(uses).count();
    let scenes = s.scenes.scenes.iter();
    let lit = scenes.filter(|scene| scene.on && (scene.lights.is_some() || scene.house.is_some()));
    (widgets, if service.lights() { lit.count() } else { 0 })
}

fn again(s: &mut Deck) {
    // An old error says nothing about the new text.
    s.link_form.fault = None;
    s.links.lock().unwrap().cancel()
}

fn field(k: &Kit, service: Service, f: Field, part: Spot, s: &Deck, wrong: Option<&str>) -> El {
    let secret = part == Spot::Secret;
    let used = s.links.lock().unwrap().used.has(service);
    let (key, edit) = if secret {
        ("connection-secret", &s.link_form.secret)
    } else {
        ("connection-address", &s.link_form.address)
    };
    let kept = secret && used;
    let hint = if kept {
        t!("connections-saved")
    } else {
        language::text(f.hint)
    };
    let help = match wrong {
        Some(text) => text,
        None if kept => t!("connections-saved-help"),
        None => language::text(f.help),
    };
    let mut input = controls::field(language::text(f.name), edit)
        .placeholder(hint)
        .description(help)
        .height(40.)
        .invalid(wrong.is_some())
        .on_edit(move |s: &mut Deck| {
            if secret {
                &mut s.link_form.secret
            } else {
                &mut s.link_form.address
            }
        })
        .on_change(|s: &mut Deck, _| again(s))
        .on_submit(move |s: &mut Deck, _| connect(s, service));
    if secret {
        input = input.secure()
    }
    let color = if wrong.is_some() { alarm() } else { ui(0.74) };
    col()
        .w_full()
        .gap(6.)
        .key(format!("{key}-room"))
        .on_press(move |_: &mut Deck, tx: &mut rune::Tx| tx.focus(key, false))
        .child(body(language::text(f.name)))
        .child(input.build(k).key(key))
        .child(muted(help).color(color).w_full().wrap())
}

fn steps(c: &dyn Connection) -> El {
    let mut list = col().w_full().gap(14.);
    for (i, step) in c.steps().iter().enumerate() {
        let number = el()
            .size(24., 24.)
            .center()
            .radius(12.)
            .fill(ui(0.4))
            .child(label((i + 1).to_string(), 12.5, ui(0.98)));
        let text = body(language::text(step)).min_w(0.).grow(1.).shrink();
        list = list.child(
            row()
                .key(format!("connection-step-{i}"))
                .w_full()
                .gap(12.)
                .child(number)
                .child(text.mt(2.).wrap()),
        )
    }
    list
}

/// Something wrong with the whole service, over its steps.
fn warning(k: &Kit, p: &Problem, overlay: bool) -> El {
    let text = col()
        .min_w(0.)
        .grow(1.)
        .shrink()
        .gap(3.)
        .child(body(p.title).wrap())
        .child(muted(p.text).color(ui(0.86)).w_full().wrap());
    controls::card(row())
        .key("connection-problem")
        .role("alert")
        .w_full()
        .px(14.)
        .py(12.)
        .radius(12.)
        .center_y()
        .gap(12.)
        .child(text)
        .children(overlay.then(|| overlay_button(k, "overlay-on")))
}

pub fn page(s: &Deck, c: &'static dyn Connection, w: f32, k: &Kit) -> El {
    let service = c.service();
    let (used, step) = {
        let hub = s.links.lock().unwrap();
        let mine = hub.attempt.as_ref().filter(|a| a.service == service);
        (hub.used.clone(), mine.map(|a| a.step))
    };
    let has = used.has(service);
    let off = c.far() && !s.active;
    let fault = match step {
        _ if off => Some(Fault::Overlay),
        Some(Step::Failed(why)) => Some(why),
        _ => s.link_form.fault,
    };
    let busy = match step {
        Some(Step::PressButton) => Some(id!("connections-hue-button")),
        Some(Step::Trying | Step::Authorize) => Some(c.busy()),
        _ => None,
    };
    let wrong = fault.map(|why| (why, problem(c, why)));
    let at = |spot: Spot| {
        let here = wrong.as_ref().filter(|(_, p)| p.spot == spot);
        here.map(|(_, p)| p.text)
    };

    let title = if has {
        t!("connections-change", name = c.name())
    } else {
        t!("connections-connect-title", name = c.name())
    };
    let back = row()
        .key("connections-back")
        .role("button")
        .label(t!("connections-all"))
        .h(36.)
        .center_y()
        .gap(6.)
        .focusable(true)
        .clickable()
        .child(icons::symbol("left", 15., ui(0.8)))
        .child(body(t!("connections-all")).color(ui(0.8)))
        .on_press(show);
    let head = row()
        .w_full()
        .center_y()
        .gap(14.)
        .mb(8.)
        .child(tile(c, 48.))
        .child(
            col()
                .min_w(0.)
                .grow(1.)
                .shrink()
                .gap(3.)
                .child(
                    rune::text(title)
                        .font(rune::TextStyle::new(18., 600.))
                        .color(ui(0.98))
                        .wrap(),
                )
                .child(muted(language::text(c.about())).wrap()),
        );

    let ready = filled(s, c, has);
    let mut form = col().w_full().gap(14.);
    for (part, f) in [(Spot::Address, c.address()), (Spot::Secret, c.secret())] {
        form = form.children(f.map(|f| field(k, service, f, part, s, at(part))))
    }
    let code = service == Service::Twitch && step == Some(Step::Authorize);
    form = form.children(code.then(|| sign_in(s, k)));
    let mut press = row().w_full().center_y().flex_wrap().gap(12.);
    if let Some(busy) = busy {
        press = press
            .child(
                body(language::text(busy))
                    .key("connection-busy")
                    .role("status")
                    .wrap(),
            )
            .child(
                button(k, "connection-cancel", t!("common-cancel"), false)
                    .on_press(|s: &mut Deck| s.links.lock().unwrap().cancel()),
            )
    } else {
        let retry = matches!(wrong, Some((why, Problem { spot: Spot::Page, .. })) if !matches!(why, Fault::Denied | Fault::Overlay));
        let name = if retry {
            t!("common-try-again")
        } else {
            language::text(c.press())
        };
        let button = button(k, "connection-connect", name, true);
        press = press.child(if ready && !off {
            button.on_press(move |s: &mut Deck| connect(s, service))
        } else {
            controls::interactive(button, true).opacity(0.5)
        });
        if !ready {
            press = press.child(muted(t!("connections-fill-in")).min_w(0.).shrink().wrap())
        }
    }
    form = form.child(press);

    let wide = w >= 620.;
    let half = if wide { (w - 72.) / 2. } else { w - 40. };
    let both = if wide { row().gap(32.) } else { col().gap(20.) };
    let card = both
        .w_full()
        .px(20.)
        .py(20.)
        .radius(14.)
        .fill(ui(0.3))
        .child(el().key("connection-steps").w(half).child(steps(c)))
        .child(el().w(half).child(form));

    let replaces = replaced(&used, service).map(|old| {
        let text = t!("connections-replaces", old = old.name(), new = c.name());
        muted(text).color(ui(0.86)).w_full().wrap()
    });
    let problem = wrong
        .as_ref()
        .filter(|(_, p)| p.spot == Spot::Page)
        .map(|(_, p)| warning(k, p, off));
    col()
        .w(w)
        .min_h(0.)
        .gap(10.)
        .scroll(rune::ScrollSpec::default())
        .child(back)
        .child(head)
        .children(problem)
        .children(replaces)
        .child(card)
        .children(has.then(|| removal(k, c, off)))
        .child(el().h(16.))
}

/// Only this site is opened, whatever the answer says.
pub const TWITCH: &str = "https://www.twitch.tv/";

/// The code to compare on the page of Twitch, and the way there.
fn sign_in(s: &Deck, k: &Kit) -> El {
    let (code, link) = {
        let t = &s.links.lock().unwrap().twitch;
        (t.code.clone(), t.link.clone())
    };
    let shown = rune::text(code)
        .font(rune::TextStyle::new(30., 700.))
        .color(ui(0.98))
        .key("connection-code");
    let open = link.starts_with(TWITCH).then(|| {
        button(k, "connection-open", t!("connections-twitch-open"), true)
            .on_press(move |_: &mut Deck| platform::open_link(&link))
    });
    col()
        .w_full()
        .gap(10.)
        .child(muted(t!("connections-twitch-code")))
        .child(shown)
        .child(row().children(open))
}

/// Only the overlay can forget what it knows about its services.
fn removal(k: &Kit, c: &'static dyn Connection, off: bool) -> El {
    let button = button(k, "connection-remove", t!("common-remove"), false);
    let button = if off {
        controls::interactive(button, true).opacity(0.5)
    } else {
        button.on_press(|s: &mut Deck| s.link_form.removing = true)
    };
    controls::setting(
        &t!("connections-remove", name = c.name()),
        t!("connections-remove-help"),
        button,
    )
}

pub fn question(s: &Deck, c: &'static dyn Connection, k: &Kit, layer: &mut Vec<El>) {
    let service = c.service();
    let close = |s: &mut Deck| s.link_form.removing = false;
    let (widgets, scenes) = uses(s, service);
    let mut text = Vec::new();
    if widgets + scenes > 0 {
        text.push(t!(
            "connections-remove-uses",
            widgets = widgets,
            scenes = scenes
        ))
    }
    text.push(t!("connections-remove-detail").into());
    if c.pauses() {
        text.push(t!("connections-remove-pause").into())
    }
    let keep = button(k, "connection-keep", t!("connections-keep"), false).on_press(close);
    let remove = face(
        k,
        "connection-forget",
        t!("common-remove"),
        ButtonVariant::Danger,
    )
    .on_press(move |s: &mut Deck| {
        close(s);
        let kept = s.links.lock().unwrap().remove(service);
        told(s, kept);
        if kept {
            settle(s);
            access::audit(s, "remove connection", c.name())
        }
    });
    let title = t!("connections-remove-question", name = c.name());
    controls::dialog("connection-removal", title, 500.)
        .on_close(close)
        .child(body(text.join(" ")).w_full().wrap())
        .child(controls::footer().child(keep).child(remove))
        .build(k, layer)
}
