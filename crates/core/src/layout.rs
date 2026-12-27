pub mod touch;
mod turn;

pub use margo_layout::layout::*;
pub use turn::*;

use super::*;

/// Selects no widget, so that the screen itself shows its settings.
pub const NONE: usize = usize::MAX;

pub fn select(s: &mut Deck, i: usize) {
    s.folder.record = None;
    s.edit.reposition = false;
    s.edit.sensor_blocked = false;
    s.edit.thresholds = Default::default();
    s.edit.styling = false;
    for menu in &mut s.edit.gauge_menus {
        menu.close();
    }
    s.motion_menu.close();
    s.font_menu.close();
    s.lookup.close();
    s.keyboard_menu.close();
    s.edit.selected = i;
    s.tools.browsing = false;
    s.edit.menu = None;
    for state in &mut s.sensors {
        state.close();
    }
    s.edit.ghost = None;
    s.edit.moving = None;
    if let Some(&item) = s.layouts[s.page].get(i) {
        if item.stack.behind {
            bring(&mut s.layouts[s.page], i)
        }
        devices::load_labels(s, item);
        if folder::holds(item.kind) {
            folder::select(s, item.id)
        } else if item.kind == timers::KIND {
            timers::select(s, item.id, 0)
        } else if item.kind == kinds::POWER {
            power::select(s)
        } else if item.kind == kinds::LAG {
            lag::select(s)
        } else if item.kind == kinds::RACE {
            race::select(s)
        } else if item.kind == kinds::OWN {
            own::select(s, item.id)
        } else if work::asks(item.kind) {
            work::select(s, item)
        }
        s.region = item.kind.saturating_sub(10);
    }
}
