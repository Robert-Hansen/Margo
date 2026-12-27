//! One page for everything that needs an address, a password or a sign-in. It lists the services
//! that were added, adds others and sets them up.
mod empty;
mod picker;
pub mod scenes;
mod setup;

pub use margo_connections_base::{Connection, Fault, Service, Spot, problem};
pub use margo_ui_profiles::connections::*;
pub use picker::found;
pub use setup::{connect, uses};

use attempt::View;
use controls::{Feedback, body, group, muted};
use margo_connections_base::{Fix, Look, Tone, tile};
use margo_ui_profiles::*;
use rune::{El, col, el, oklcha, row};
use rune_kit::{ButtonVariant, Kit};

/// Every service, in the order in which they pass by on the empty page.
static ALL: [&dyn Connection; 8] = [
    &margo_connections_discord::Discord,
    &margo_connections_calendar::Calendar,
    &margo_connections_hue::Hue,
    &margo_connections_youtube_music::YouTubeMusic,
    &margo_connections_obs::Obs,
    &margo_connections_twitch::Twitch,
    &margo_connections_unifi::Unifi,
    &margo_connections_home_assistant::HomeAssistant,
];

pub fn of(service: Service) -> &'static dyn Connection {
    *ALL.iter()
        .find(|c| c.service() == service)
        .expect("every service is in the list")
}

/// Text that says something is wrong.
fn alarm() -> rune::Color {
    if LIGHT.get() {
        oklcha(0.5, 0.17, 35., 1.)
    } else {
        oklcha(0.82, 0.1, 40., 1.)
    }
}

fn button(k: &Kit, key: &str, name: &str, primary: bool) -> El {
    let variant = if primary {
        ButtonVariant::Contrast
    } else {
        ButtonVariant::Neutral
    };
    face(k, key, name, variant)
}

fn face(k: &Kit, key: &str, name: &str, variant: ButtonVariant) -> El {
    controls::button(name)
        .variant(variant)
        .on_press(|_: &mut Deck| {})
        .build(k)
        .clickable()
        .key(key.to_owned())
}

fn add_button(k: &Kit) -> El {
    let button = button(k, "connections-add", t!("connections-add"), true)
        .on_press(|s: &mut Deck| pick(s, ""));
    let words: Vec<_> = ALL.iter().map(|c| c.name()).collect();
    finder::findable(button, t!("connections-add"), &words.join(" "))
}

fn overlay_button(k: &Kit, key: &str) -> El {
    button(k, key, Fix::Overlay.name(), false).on_press(deck::start)
}

pub fn panel(s: &Deck, w: f32, k: &Kit) -> El {
    let view = s.links.lock().unwrap().view;
    match view {
        View::Setup(service) if !s.access.viewer => setup::page(s, of(service), w, k),
        _ => list(s, w, k),
    }
}

/// How many of the services in use need a hand.
pub fn broken(s: &Deck) -> usize {
    let used = s.links.lock().unwrap().used.all().to_vec();
    used.into_iter()
        .filter(|&(service, on)| on && of(service).look(s).tone == Tone::Bad)
        .count()
}

fn list(s: &Deck, w: f32, k: &Kit) -> El {
    let used = s.links.lock().unwrap().used.all().to_vec();
    if used.is_empty() {
        return empty::page(s, w, k);
    }
    let mut lines: Vec<_> = used
        .into_iter()
        .map(|(service, on)| {
            let c = of(service);
            let look = if on {
                c.look(s)
            } else {
                Look::calm(t!("common-off"))
            };
            (c, on, look)
        })
        .collect();
    // What needs a hand comes first. The rest stays in the order it was added in.
    lines.sort_by_key(|(_, _, look)| look.tone != Tone::Bad);
    let rows = lines
        .into_iter()
        .map(|(c, on, look)| entry(s, k, c, on, look))
        .collect();
    let help = muted(t!("connections-help"));
    let head = row()
        .w_full()
        .center_y()
        .gap(20.)
        .child(help.min_w(0.).grow(1.).shrink().wrap())
        .children((!s.access.viewer).then(|| add_button(k)));
    col().w(w).min_h(0.).gap(4.).child(head).child(
        col()
            .w(w)
            .min_h(0.)
            .grow(1.)
            .key("connections-list")
            .scroll(rune::ScrollSpec::default())
            .child(group(w, rows))
            .child(el().h(16.)),
    )
}

fn entry(s: &Deck, k: &Kit, c: &'static dyn Connection, on: bool, look: Look) -> El {
    let (key, service) = (c.key(), c.service());
    let (dot, color) = match look.tone {
        Tone::Good => (oklcha(0.72, 0.15, 150., 1.), ui(0.8)),
        Tone::Calm => (ui(0.6), ui(0.74)),
        Tone::Bad => (brand(), alarm()),
    };
    let state = row()
        .gap(7.)
        .child(el().size(8., 8.).mt(5.).radius(4.).fill(dot))
        .child(muted(look.text).color(color).min_w(0.).shrink().wrap());
    let title = col()
        .min_w(0.)
        .grow(1.)
        .shrink()
        .gap(2.)
        .child(body(c.name()))
        .child(state);
    let mut end = row().center_y().gap(8.);
    if !s.access.viewer {
        // These lead to its page themselves.
        let opens = matches!(
            look.fix,
            Some(Fix::Connect | Fix::Password | Fix::Token | Fix::Link)
        );
        end = end.children(look.fix.map(|fix| {
            button(k, &format!("fix-{key}"), fix.name(), false)
                .on_press(move |s: &mut Deck| mend(s, service, fix))
        }));
        if !opens {
            let face = button(k, &format!("change-{key}"), t!("common-change"), false);
            end = end.child(
                face.label(t!("connections-change", name = c.name()))
                    .on_press(move |s: &mut Deck| set_up(s, service)),
            )
        }
        end = end.children(c.pauses().then(|| switch(k, c, on)));
    }
    let line = row()
        .key(format!("connection-{key}"))
        .w_full()
        .min_h(62.)
        .py(9.)
        .center_y()
        .gap(14.)
        .child(tile(c, 36.))
        .child(title)
        .child(end);
    finder::findable(line, c.name(), language::text(c.words()))
}

fn switch(k: &Kit, c: &'static dyn Connection, on: bool) -> El {
    let name = t!("connections-use", name = c.name());
    controls::toggle(&name, on)
        .on_toggle(move |s: &mut Deck| {
            let kept = s.links.lock().unwrap().used.switch(c.service(), !on);
            told(s, kept);
            access::audit(s, "switch connection", c.name())
        })
        .build(k)
        .key(format!("use-{}", c.key()))
        .ml(6.)
}

/// Says when the list of connections could not be saved.
fn told(s: &mut Deck, kept: bool) {
    if kept {
        s.status.clear()
    } else {
        s.status = notices::check(t!("connections-not-saved"))
    }
}

fn mend(s: &mut Deck, service: Service, fix: Fix) {
    match fix {
        Fix::Again => s.links.lock().unwrap().retry(service),
        Fix::Overlay => deck::start(s),
        Fix::SignIn => open_music(s),
        Fix::Connect | Fix::Password | Fix::Token | Fix::Link => set_up(s, service),
    }
}

/// Shows the account of Music on the display.
fn open_music(s: &Deck) {
    if let Some(o) = &s.output {
        o.update(|d, tx| {
            d.ytm.show_account();
            tx.animated()
        })
    }
}

/// Forgets what was typed as soon as the service is connected or its page is left.
pub fn settle(s: &mut Deck) {
    let listed = s.links.lock().unwrap().view == View::List;
    let form = &mut s.link_form;
    if listed && !(form.secret.text.is_empty() && form.address.text.is_empty()) {
        form.address = Default::default();
        form.secret = Default::default()
    }
}

/// The questions of the page, over the Preferences.
pub fn dialogs(s: &Deck, k: &Kit, w: f32, h: f32, layer: &mut Vec<El>) {
    if s.panel != CONNECTIONS || s.access.viewer {
        return;
    }
    if s.link_form.picking {
        picker::dialog(s, k, w, h, layer)
    }
    let view = s.links.lock().unwrap().view;
    if let (true, View::Setup(service)) = (s.link_form.removing, view) {
        setup::question(s, of(service), k, layer)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_logo_can_be_drawn() {
        for (logo, _) in ALL.iter().filter_map(|c| c.logo()) {
            assert_eq!(logo.view_box(), Some([0., 0., 24., 24.]), "{}", logo.name);
            assert_eq!(logo.body.matches("<path").count(), 1, "{}", logo.name);
        }
    }
}
