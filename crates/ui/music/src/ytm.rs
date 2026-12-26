pub mod alike;
pub mod appearance;
mod bar;
mod browser;
pub mod calm;
pub mod discord;
mod keyboard;
pub mod lines;
pub mod menu;
mod pages;
mod parts;
mod player;
mod scenes;
pub mod search;
mod settings;
mod sidebar;
pub mod sound;
mod stage;
pub mod stats;
pub mod touch;
mod upcoming;

pub use browser::*;
pub use discord::APP_ID as DISCORD_APP;
pub use keyboard::*;
pub use margo_ui_kit::ytm::*;
pub use parts::*;
pub use player::*;
pub use scenes::*;
pub use search::{found_scene, results_scene, suggest_scene};
pub use settings::*;
pub use sidebar::*;
pub use stage::phase_at;

use super::*;
use bar::fit;
use serde_json::json;
use stage::sleeve;
use touch::Picker;
use touch::TOUCH;

fn clock(t: u64) -> String {
    format!("{}:{:02}", t / 60, t % 60)
}

fn disc(u: f32) -> El {
    music_mark(u, 50.)
}

pub fn shell(s: &Deck, w: f32, h: f32) -> El {
    let u = (w / 1480.).min(h / 680.);
    // Below the large view nothing is drawn once it is there.
    let page = (s.ytm.calm() < 1.).then(|| player_page(s, w, h, u).absolute(0., 0.));
    let app = el()
        .size(w, h)
        .children(page)
        .children(calm::view(s, w, h))
        .on_any_press(|s: &mut Deck, _, _, _| s.ytm.touched());
    touch::panels(s, app, u)
}

fn player_page(s: &Deck, w: f32, h: f32, u: f32) -> El {
    let m = &s.ytm;
    let width = w - 48. * u;
    let body = h - if m.now().is_some() { 192. * u } else { 48. * u };
    let f = if m.now().is_some() { m.progress() } else { 0. };
    m.wide.set(stage::wide(width, u));
    let mut app = col().size(w, h).center().gap(16. * u).fill(ink(0.135));
    if f > 0. {
        app = app.child(appearance::background(m, w, h).absolute(0., 0.).opacity(f))
    }
    let mut middle = el().size(width, body).clip_rounded(0.);
    if f < 1. {
        let b = browser(s, width, body, u)
            .absolute(0., -44. * u * f)
            .opacity(1. - f);
        middle = middle.child(if m.expanded { b.inert() } else { b })
    }
    if f > 0. {
        let p = stage::stage(s, width, body, u)
            .absolute(0., (1. - f) * body * 0.52)
            .opacity(f);
        middle = middle.child(if m.expanded { p } else { p.inert() })
    }
    middle = middle
        .children(upcoming::undo(m, width, body, u))
        .children(menu::aside(s, width, body, u))
        .children(sound::panel(s, width, body, u));
    app = app.child(middle);
    if m.now().is_some() {
        app = app.child(
            dock(s, width, u)
                .key("ytm-dock")
                .on_drag(move |s: &mut Deck, d, tx| {
                    s.ytm.pull(d, body);
                    tx.instant()
                })
                .claims_drag_axis(false),
        )
    }
    if f > 0. && f < 1. {
        app = app.child(stage::flight(s, [width, body], [24. * u, 22. * u], u))
    }
    app
}

#[cfg(test)]
mod tests;
