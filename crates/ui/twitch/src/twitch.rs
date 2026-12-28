//! The widgets for Twitch: what others stream, and what a streamer needs at hand. The helper
//! program does the talking; the state is in `Hub::twitch`.
mod ask;
mod chat;
mod parts;
mod samples;
mod settings;
mod stream;
#[cfg(test)]
mod tests;
mod watch;
mod write;

pub use margo_ui_kit::twitch::*;
pub use samples::*;
pub use settings::settings;
pub use write::screen;

use super::*;
use pen::{Pen, light, over, width};
use serde_json::{Value, json};

/// The smallest side of something to touch, in pixels of the display.
const TOUCH: f32 = 68.;
/// Below the title of a widget starts its list.
const HEAD: f32 = 64.;

/// One widget while it is drawn.
struct View<'a> {
    s: &'a Deck,
    t: &'a Twitch,
    item: layout::Widget,
    /// A picture of the widget, which nobody can touch.
    still: bool,
}

fn title(kind: usize) -> &'static str {
    match kind {
        kinds::TWITCH_LIVE => t!("widgets-twitch-live"),
        kinds::TWITCH_CHAT => t!("widgets-twitch-chat"),
        kinds::TWITCH_CHANNEL => t!("widgets-twitch-channel"),
        kinds::TWITCH_STREAM => t!("widgets-twitch-stream"),
        kinds::TWITCH_EVENTS => t!("widgets-twitch-events"),
        kinds::TWITCH_ASK => t!("widgets-twitch-ask"),
        kinds::TWITCH_ADS => t!("widgets-twitch-ads"),
        _ => t!("widgets-twitch-raid"),
    }
}

/// What a widget is made for, in pixels of the display. Smaller ones shrink a little.
fn base(kind: usize) -> [f32; 2] {
    match kind {
        kinds::TWITCH_LIVE => [400., 290.],
        kinds::TWITCH_CHAT => [620., 170.],
        kinds::TWITCH_CHANNEL => [300., 290.],
        kinds::TWITCH_STREAM => [500., 290.],
        kinds::TWITCH_EVENTS => [420., 290.],
        kinds::TWITCH_ASK => [560., 600.],
        kinds::TWITCH_ADS => [480., 300.],
        _ => [400., 290.],
    }
}

pub fn draw(s: &Deck, item: layout::Widget, w: f32, h: f32, preview: bool) -> El {
    let kind = item.kind;
    let name = title(kind);
    if !preview && let Some(rest) = connections::rest(s, kind) {
        let words = ["radio", name, t!("twitch-connect-help")];
        return connections::asleep(s, rest, words, kind, w, h);
    }
    let hub = s.links.lock().unwrap();
    let sample;
    let t = if preview && !hub.twitch.ready() {
        sample = Twitch::sample();
        &sample
    } else {
        &hub.twitch
    };
    let notice = |text: &str, fix: bool| {
        connections::notice(s, "radio", name, text, fix.then_some(kind), w, h)
    };
    if !t.shows() {
        return match t.state.as_str() {
            "stopped" => connections::stopped(s, "radio", name, kind, w, h),
            "locked" => connections::locked(s, "radio", name, kind, w, h),
            "expired" => notice(t!("twitch-sign-in-again"), true),
            "lost" => notice(t!("twitch-lost-help"), false),
            _ => notice(t!("common-connecting"), false),
        };
    }
    if matches!(kind, kinds::TWITCH_ASK | kinds::TWITCH_ADS) && !t.me.partner {
        return notice(t!("twitch-partners"), false);
    }
    let v = View {
        s,
        t,
        item,
        still: preview,
    };
    // Without a size of its own it shows a usual one, and not the smallest.
    let [bw, bh] = base(kind);
    let base = if item.w == 0 {
        [bw, bh.max(450.)]
    } else {
        [bw, bh]
    };
    let face = |h: f32| {
        let mut p = Pen::new(item, w, h, base, 1.);
        match kind {
            kinds::TWITCH_LIVE => v.live(&mut p),
            kinds::TWITCH_CHAT => v.chat(&mut p),
            kinds::TWITCH_CHANNEL => v.one(&mut p),
            kinds::TWITCH_STREAM => v.stream(&mut p),
            kinds::TWITCH_EVENTS => v.events(&mut p),
            kinds::TWITCH_ASK => v.ask(&mut p),
            kinds::TWITCH_ADS => v.ads(&mut p),
            _ => v.raid(&mut p),
        }
        p.done()
    };
    if t.ready() {
        face(h)
    } else {
        connections::silent(w, h, face)
    }
}

fn act(s: &Deck, f: impl Fn(&mut links::Hub)) {
    f(&mut s.links.lock().unwrap())
}

/// A press that only sends an order.
fn order(v: Value) -> impl Fn(&mut Deck) + 'static {
    move |s| act(s, |hub| hub.to_twitch(v.clone()))
}
