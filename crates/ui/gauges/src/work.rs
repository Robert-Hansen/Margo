pub use margo_ui_instruments::work::*;

use super::*;

pub fn pick_stock(s: &mut Deck, id: u64, key: &str) {
    let (mut list, mode) = s.work.watchlist(id);
    if key.is_empty() {
        let old = s.work.current(id);
        list.retain(|v| v != &old);
    } else if let Some(i) = list.iter().position(|v| v == key) {
        if let Some(v) = s.work.entries.lock().unwrap().get_mut(&id) {
            v.index = i;
            v.rotated = Some(Instant::now())
        }
        return;
    } else if list.len() < 8 && valid_symbol(key) {
        list.insert(0, key.into());
    } else {
        s.status = notices::check(t!("feeds-remove-first"));
        return;
    }
    s.work.set(id, list.join(","), mode);
    save(s);
    s.work.tick(&s.layouts, s.scenes.wants_meetings())
}
