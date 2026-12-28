//! The widgets for UniFi: the network at home, and who and what is there. The helper program
//! does the talking; the state is in `Hub::unifi`.
mod card;
mod devices;
mod door;
mod guest;
mod network;
mod parts;
mod rooms;
mod samples;
mod settings;
mod soon;
#[cfg(test)]
mod tests;

pub use card::{needs, waits};
pub use margo_ui_kit::unifi::*;
pub use samples::*;
pub use settings::settings;

use super::*;
use pen::Pen;
use serde_json::json;
use sheet::Sheet;

/// Below the title of a widget starts its list.
const HEAD: f32 = 64.;

/// One widget while it is drawn.
struct View<'a> {
    t: &'a Unifi,
    item: layout::Widget,
    sheet: Sheet,
}

fn title(kind: usize) -> &'static str {
    match kind {
        kinds::UNIFI_INTERNET => t!("widgets-unifi-internet"),
        kinds::UNIFI_EQUIPMENT => t!("widgets-unifi-equipment"),
        kinds::UNIFI_NEW => t!("widgets-unifi-new"),
        kinds::UNIFI_GUEST => t!("widgets-unifi-guest"),
        kinds::UNIFI_PORTS => t!("widgets-unifi-ports"),
        kinds::UNIFI_BELL => t!("widgets-unifi-bell"),
        kinds::UNIFI_CAMERAS => t!("widgets-unifi-cameras"),
        kinds::UNIFI_HOME => t!("widgets-unifi-home"),
        kinds::UNIFI_DEVICES => t!("widgets-unifi-devices"),
        _ => t!("widgets-unifi-rooms"),
    }
}

/// What a widget is made for, in pixels of the display. Smaller ones shrink a little.
fn base(kind: usize) -> [f32; 2] {
    match kind {
        kinds::UNIFI_CAMERAS => [250., 200.],
        kinds::UNIFI_PORTS => [400., 200.],
        _ => [300., 200.],
    }
}

/// What a widget cannot do without.
fn part(kind: usize) -> &'static str {
    match kind {
        kinds::UNIFI_INTERNET => "flow",
        kinds::UNIFI_EQUIPMENT | kinds::UNIFI_PORTS => "gear",
        kinds::UNIFI_NEW | kinds::UNIFI_HOME | kinds::UNIFI_DEVICES => "clients",
        kinds::UNIFI_GUEST => "wifi",
        kinds::UNIFI_BELL | kinds::UNIFI_CAMERAS => "cameras",
        _ => "sensors",
    }
}

/// The size that the library shows.
const USUAL: [f32; 2] = [520., 450.];

/// Which half of the console a widget reads: the network, or cameras and sensors.
fn protects(kind: usize) -> bool {
    matches!(
        kind,
        kinds::UNIFI_BELL | kinds::UNIFI_CAMERAS | kinds::UNIFI_ROOMS
    )
}

pub fn draw(s: &Deck, item: layout::Widget, w: f32, h: f32, preview: bool) -> El {
    let kind = item.kind;
    let name = title(kind);
    if !preview && let Some(rest) = connections::rest(s, kind) {
        let words = ["wifi", name, t!("unifi-connect-help")];
        return connections::asleep(s, rest, words, kind, w, h);
    }
    let chosen = s.work.config(item.id).unwrap_or_default().0;
    let hub = s.links.lock().unwrap();
    let sample;
    // In the library a widget shows what it is for, even before its data was ever read.
    let lone = kind == kinds::UNIFI_INTERNET && hub.unifi.flow.is_none();
    let unread = item.id == 0 && (hub.unifi.awaits(part(kind)) || lone);
    let t = if preview && (!hub.unifi.ready() || unread) {
        sample = Unifi::sample();
        &sample
    } else {
        &hub.unifi
    };
    let notice = |text: &str, fix: bool| {
        connections::notice(s, "wifi", name, text, fix.then_some(kind), w, h)
    };
    if !t.shows() {
        return match t.state.as_str() {
            "stopped" => connections::stopped(s, "wifi", name, kind, w, h),
            "locked" => connections::locked(s, "wifi", name, kind, w, h),
            "refused" | "address" => notice(t!("unifi-key-refused-help"), true),
            "changed" => notice(t!("unifi-changed-help"), true),
            "old" => notice(t!("unifi-old-help"), false),
            "lost" => notice(t!("unifi-lost-help"), false),
            _ => notice(t!("common-connecting"), false),
        };
    }
    if protects(kind) && !t.console.protect {
        return notice(t!("unifi-no-protect"), false);
    }
    if !protects(kind) && !t.console.network {
        return notice(t!("unifi-no-network"), false);
    }
    let v = View {
        t,
        item,
        sheet: Sheet::new(s, item.id, preview),
    };
    // Without a size of its own it shows a usual one, and not the smallest.
    let base = if item.w == 0 { USUAL } else { base(kind) };
    let face = |h: f32| {
        let mut p = Pen::new(item, w, h, base, 1.);
        match kind {
            kinds::UNIFI_INTERNET => v.internet(&mut p),
            kinds::UNIFI_EQUIPMENT => v.equipment(&mut p),
            kinds::UNIFI_NEW => v.news(&mut p),
            kinds::UNIFI_GUEST => v.guest(&mut p),
            kinds::UNIFI_PORTS => v.ports(&mut p, &chosen),
            kinds::UNIFI_BELL => v.bell(&mut p),
            kinds::UNIFI_CAMERAS => v.cameras(&mut p, &chosen),
            kinds::UNIFI_HOME => v.people(&mut p),
            kinds::UNIFI_DEVICES => v.devices(&mut p),
            _ => v.rooms(&mut p),
        }
        p.done()
    };
    if t.ready() {
        face(h)
    } else {
        connections::silent(w, h, face)
    }
}

fn act(s: &Deck, f: impl FnOnce(&mut links::Hub)) {
    f(&mut s.links.lock().unwrap())
}
