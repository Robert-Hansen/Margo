//! One page for everything that needs an address, a password or a sign-in. Widgets that are
//! not set up yet lead here, so nothing has to be typed twice.
use super::*;

use attempt::View;
use links::{HERE, LIGHTS, OBS};
use used::Service;

/// Open the page in this window.
pub fn show(s: &mut Deck) {
    s.commands.edit = None;
    s.link_form = Default::default();
    s.links.lock().unwrap().leave();
    s.panel = CONNECTIONS
}

/// Open the page of one service, to set it up or change it.
pub fn set_up(s: &mut Deck, service: Service) {
    show(s);
    let mut hub = s.links.lock().unwrap();
    let address = match service {
        Service::Obs if hub.host.is_empty() => HERE,
        Service::Obs => &hub.host,
        Service::Home if hub.lamps.hue == Some(false) => &hub.lamps.address,
        Service::Unifi => hub.console(),
        // A link to a calendar opens it for everybody, so it is not shown again.
        _ => "",
    };
    s.link_form.address = rune::TextEdit::new(address);
    hub.view = View::Setup(service)
}

/// Open the list of services to add.
pub fn pick(s: &mut Deck, query: &str) {
    show(s);
    s.link_form.query = rune::TextEdit::new(query);
    s.link_form.picking = true
}

/// The service that a widget shows. For lights it is known once one was added.
pub fn service(s: &Deck, kind: usize) -> Option<Service> {
    Some(match kind {
        OBS => Service::Obs,
        calendar::KIND => Service::Calendar,
        voice::KIND => Service::Discord,
        kinds::HOUSE => Service::Home,
        ytm::KIND => Service::Music,
        kind if kinds::is_twitch(kind) => Service::Twitch,
        kind if kinds::is_unifi(kind) => Service::Unifi,
        _ => {
            let used = &s.links.lock().unwrap().used;
            let mut lights = [Service::Hue, Service::Home].into_iter();
            return lights.find(|l| used.has(*l));
        }
    })
}

/// Why a widget gets nothing: its service was not added, or it is paused.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Rest {
    Unset,
    Paused,
}

pub fn rest(s: &Deck, kind: usize) -> Option<Rest> {
    let service = service(s, kind);
    let hub = s.links.lock().unwrap();
    if !hub.loaded || s.access.viewer || kind == LIGHTS && hub.used.lights_on() {
        return None;
    }
    match service {
        Some(service) if hub.used.on(service) => None,
        Some(service) if hub.used.has(service) => Some(Rest::Paused),
        _ => Some(Rest::Unset),
    }
}

fn go(s: &mut Deck, kind: usize) {
    match (rest(s, kind), service(s, kind)) {
        (Some(Rest::Paused), _) => show(s),
        (_, Some(service)) => set_up(s, service),
        _ => pick(s, t!("widgets-lights")),
    }
}

/// Open the page from the touch display, in the settings window.
fn open(s: &mut Deck, kind: usize) {
    match &s.controller {
        Some(c) => {
            c.update(move |d, _| go(d, kind));
            c.open()
        }
        None => go(s, kind),
    }
}

/// A widget whose service may not connect.
pub fn asleep(
    s: &Deck,
    rest: Rest,
    [glyph, title, help]: [&str; 3],
    kind: usize,
    w: f32,
    h: f32,
) -> El {
    let (text, name) = match rest {
        Rest::Unset => (help, t!("common-set-up")),
        Rest::Paused => (t!("connections-paused"), t!("common-open")),
    };
    let button = Some((format!("set-up-{kind}"), name));
    let press = move |s: &mut Deck| open(s, kind);
    page(s, glyph, title, text, button, press, w, h)
}

/// A widget that cannot show anything yet. With `kind` it has a button to this page. Widgets
/// hold the hub while they draw, so this must not ask for it.
pub fn notice(
    s: &Deck,
    glyph: &str,
    title: &str,
    text: &str,
    kind: Option<usize>,
    w: f32,
    h: f32,
) -> El {
    let button = kind.map(|kind| (format!("set-up-{kind}"), t!("common-set-up")));
    let press = move |s: &mut Deck| open(s, kind.unwrap_or_default());
    page(s, glyph, title, text, button, press, w, h)
}

/// A widget whose service did not answer for long. Its button looks at once.
pub fn stopped(s: &Deck, glyph: &str, title: &str, kind: usize, w: f32, h: f32) -> El {
    again(s, [glyph, title, t!("common-not-found")], kind, w, h)
}

/// A widget whose password is in a store that does not open.
pub fn locked(s: &Deck, glyph: &str, title: &str, kind: usize, w: f32, h: f32) -> El {
    again(s, [glyph, title, t!("player-lights-locked")], kind, w, h)
}

fn again(s: &Deck, [glyph, title, text]: [&str; 3], kind: usize, w: f32, h: f32) -> El {
    let button = Some((format!("again-{kind}"), t!("common-try-again")));
    let press = move |s: &mut Deck| s.links.lock().unwrap().again(kind);
    page(s, glyph, title, text, button, press, w, h)
}

/// A widget that shows what it knew before its service went silent. The sign below it takes a
/// little of the height that `face` gets.
pub fn silent(w: f32, h: f32, face: impl FnOnce(f32) -> El) -> El {
    let u = (w / 320.).min(h / 240.);
    let high = 32. * u;
    let text = fitted(
        t!("connections-no-answer"),
        18. * u,
        w - 60. * u,
        pen::amber(),
    );
    let sign = row()
        .size(w, high)
        .center()
        .gap(8. * u)
        .child(icons::symbol("caution", 20. * u, pen::amber()))
        .child(text);
    let face = el().size(w, h - high).child(face(h - high));
    col().size(w, h).child(face).child(sign)
}

/// The page for a widget that needs something first, with a button that leads there.
#[expect(
    clippy::too_many_arguments,
    reason = "all of it differs between the callers"
)]
pub fn page(
    s: &Deck,
    glyph: &str,
    title: &str,
    text: &str,
    button: Option<(String, &'static str)>,
    press: impl Fn(&mut Deck) + 'static,
    w: f32,
    h: f32,
) -> El {
    let u = (w / 320.).min(h / 240.);
    let mut page = col()
        .size(w, h)
        .center()
        .gap(8. * u)
        .child(icons::symbol(glyph, 40. * u, ink(0.92)))
        .child(label(title, 24. * u, ink(1.)))
        .children(
            work::wrapped(text, 34, 2)
                .into_iter()
                .map(|line| fitted(&line, 18. * u, w - 20. * u, ink(0.8))),
        );
    if let Some((key, name)) = button.filter(|_| !s.access.viewer) {
        let button = el()
            .key(key)
            .size(190. * u, 68. * u)
            .mt(4. * u)
            .center()
            .radius(18. * u)
            .fill(blue())
            .label(name)
            .cursor(rune::Cursor::Pointer)
            .feedback()
            .child(label(name, 21. * u, themes::over(blue())));
        page = page.child(gesture(button, u, press))
    }
    page
}
