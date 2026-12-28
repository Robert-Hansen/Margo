//! The page with screens that others made: look at one, try it on the display, and keep it.
mod page;
pub mod scenes;
#[cfg(test)]
mod tests;

pub use margo_ui_profiles::others::*;
pub use page::page;

use backup::{Backup, Opened};
use controls::{Feedback, body, group, muted, setting};
use margo_ui_connections as connections;
use margo_ui_connections::Service;
use margo_ui_profiles::*;
use rune::{El, Tx, col, el, oklcha, row, text};
use rune_kit::{ButtonVariant, Kit};
use serde_json::Value;
use std::collections::BTreeSet;

/// Asks for the screens when the page opens, and takes in what arrives.
pub fn settle(s: &mut Deck) -> bool {
    if s.panel != GALLERY || s.access.viewer {
        let used = s.others.open.is_some() || s.others.taken.is_some() || s.others.failed;
        if used {
            s.others.open = None;
            s.others.taken = None;
            s.others.failed = false
        }
        // What was asked for still arrives.
        return take_in(s) | used;
    }
    // Nobody loses the screen they look at, and after an error they try again themselves.
    let may = s.others.open.is_none() && s.others.state.step != Step::Failed;
    let asked = may && s.others.state.ask();
    take_in(s) | asked
}

fn take_in(s: &mut Deck) -> bool {
    let mut changed = false;
    while let Some(answer) = s.others.state.poll() {
        changed = true;
        match answer {
            // What was here stays when GitHub does not answer.
            Answer::List(None) | Answer::Screen(_, None) => {}
            Answer::List(Some(list)) => show(s, list),
            Answer::Screen(i, Some(json)) => {
                if let Some(offer) = s.others.offers.get_mut(i) {
                    offer.content = read(Some(&json))
                }
            }
        }
    }
    changed
}

fn show(s: &mut Deck, entries: Vec<Entry>) {
    let mut old = std::mem::take(&mut s.others.offers);
    let offer = |entry: Entry| {
        // The picture stays until the new one is here.
        let same = old.iter_mut().find(|o| o.entry.file == entry.file);
        let content = same.map_or_default(|o| std::mem::take(&mut o.content));
        Offer { entry, content }
    };
    s.others.offers = entries.into_iter().map(offer).collect()
}

/// A file is one screen that was saved to share, or it is not shown.
fn read(json: Option<&str>) -> Content {
    let file = json.and_then(|json| backup::read(json.as_bytes()).ok());
    let Some(mut file) = file else {
        return Content::Missing;
    };
    let [part] = &mut *file.profiles else {
        return Content::Missing;
    };
    if !part.content.shared || part.content.layouts.len() != 1 {
        return Content::Missing;
    }
    // Two widgets with one number would share their settings, and `clean` looks at the kind.
    let mut ids = BTreeSet::new();
    let widgets = part.content.layouts.iter().flatten();
    if !widgets.filter(|r| r.id != 0).all(|r| ids.insert(r.id)) {
        return Content::Missing;
    }
    clean(&mut part.content);
    let opened = unpack::opened(String::new(), Ok(file));
    // The other widgets have made-up contents of their own.
    let deck = &opened.decks[0];
    race::pose(deck);
    rain::pose(deck);
    Content::Here(Box::new(opened))
}

/// Margo saves no addresses, paths and texts in such a file. One that was changed by hand could
/// have some, and a widget would ask that address.
fn clean(content: &mut Backup) {
    content.background = None;
    content.media = Value::Null;
    // Not those of a drive: it is a path of the other computer.
    let safe = |kind| kinds::is_sensors(kind) || kinds::is_chart(kind) || folder::holds(kind);
    let widgets = content.layouts.iter().flatten();
    let safe: Vec<_> = widgets
        .filter(|r| safe(r.kind))
        .map(|r| r.id.to_string())
        .collect();
    if let Some(configs) = content.configs.as_object_mut() {
        configs.retain(|id, _| safe.contains(id))
    }
}

/// A service that a screen needs.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Needed {
    service: Service,
    ready: bool,
}

fn needed(s: &Deck, screen: &Deck) -> Vec<Needed> {
    let used = &s.links.lock().unwrap().used;
    let house = screen.layouts[0].iter().any(|r| r.kind == kinds::HOUSE);
    let wants = |service: Service| connections::uses(screen, service).0 > 0;
    let mut all: Vec<_> = [
        Service::Calendar,
        Service::Discord,
        Service::Music,
        Service::Obs,
        Service::Twitch,
        Service::Unifi,
    ]
    .into_iter()
    .filter(|service| wants(*service))
    .map(|service| Needed {
        service,
        ready: used.has(service),
    })
    .collect();
    if house {
        all.push(Needed {
            service: Service::Home,
            ready: used.has(Service::Home),
        })
    } else if wants(Service::Hue) {
        // Lights of either will do.
        let home = used.has(Service::Home);
        all.push(Needed {
            service: if home { Service::Home } else { Service::Hue },
            ready: home || used.has(Service::Hue),
        })
    }
    all
}

/// Puts a screen behind those of the profile. To try it, it is shown on the display at once.
fn take(s: &mut Deck, file: &str, trying: bool) {
    let place = s.others.offers.iter().position(|o| o.entry.file == file);
    let Some(place) = place else { return };
    let title = name(&s.others.offers[place].entry).to_owned();
    // The deck changes while the file is read, so it leaves its place for a moment.
    let content = std::mem::take(&mut s.others.offers[place].content);
    let mut done = false;
    if let Content::Here(opened) = &content
        && let Ok(file) = &opened.file
    {
        done = unpack::add_screens(s, file, &opened.screens).is_ok()
    }
    s.others.offers[place].content = content;
    s.others.failed = !done;
    if !done {
        return;
    }
    s.others.taken = Some(Taken {
        file: file.into(),
        trying,
    });
    if trying {
        let last = s.layouts.len() - 1;
        turn(s, last)
    } else {
        s.status = notices::done(t!("others-added", name = title))
    }
}

/// Shows a screen, and leaves the page open.
fn turn(s: &mut Deck, page: usize) {
    let panel = s.panel;
    select_page(s, page);
    s.panel = panel
}

/// Removes a screen again that was just added.
fn give_back(s: &mut Deck, _: &mut Tx) {
    s.others.failed = unpack::undo(s).is_err();
    if !s.others.failed {
        s.others.taken = None
    }
}

fn name(entry: &Entry) -> &str {
    entry.name.read(language::current())
}
