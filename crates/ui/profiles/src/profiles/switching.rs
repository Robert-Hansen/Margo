//! Going from one profile to another.
use super::*;

pub fn initialize(s: &mut Deck) {
    // This list stays where it is when it cannot be read. Without it nobody finds the profiles.
    match fs::read(file(0, BOOK)) {
        Ok(bytes) => match serde_json::from_slice::<Book>(&bytes) {
            Ok(book) if book.valid() => s.profiles.book = book,
            _ => s.profiles.read_only = true,
        },
        Err(e) => s.profiles.read_only = e.kind() != io::ErrorKind::NotFound,
    }
    s.profiles.book.fit(s.scenes.scenes.len());
    if s.profiles.read_only {
        s.status = t!("profiles-not-read").into();
        return;
    }
    if let Some(i) = s.profiles.book.manual {
        switch(s, i, false)
    }
}

pub fn switch(s: &mut Deck, i: usize, manual: bool) {
    let Some(id) = s.profiles.book.profiles.get(i).map(|p| p.id) else {
        return;
    };
    if s.profile != id && !available(id) {
        s.status = t!("profiles-no-layout").into();
        return;
    }
    if manual {
        let mut b = s.profiles.book.clone();
        b.manual = Some(i);
        if !commit(s, b) {
            return;
        }
    }
    if s.profile == id {
        return;
    }
    access::audit(s, "switch profile", id);
    activate(s, i)
}

pub fn shortcut(s: &mut Deck, i: usize) {
    if s.access.viewer {
        return;
    }
    if busy(s) || s.panel == PROFILES && s.profiles.building {
        s.status = notices::check(t!("profiles-finish-editing"));
        return;
    }
    if i == 0 {
        let mut b = s.profiles.book.clone();
        b.manual = None;
        commit(s, b);
        s.profiles.last = None
    } else {
        switch(s, i - 1, true)
    }
}

pub fn poll(s: &mut Deck, tx: &mut Tx) -> bool {
    if s.output.is_none() {
        return false;
    }
    let m = &s.profiles;
    let auto = m.book.manual.is_none() && !m.book.rules.is_empty();
    let picking = s.panel == PROFILES && m.building;
    let looking = auto || picking || s.scenes.wants_apps();
    if !looking && (m.book.manual.is_some() || m.current == m.book.order.rest) {
        s.profiles.scan = None;
        return false;
    }
    tx.wake_after(Duration::from_millis(400));
    let now = Instant::now();
    if looking {
        // Only one snapshot may be in flight, even when a platform helper is slow.
        if let Some(scan) = &m.scan {
            if !scan.is_finished() {
                tx.wake_after(Duration::from_millis(40));
                return false;
            }
            let Some(apps) = s
                .profiles
                .scan
                .take()
                .and_then(|job| job.join().ok())
                .flatten()
            else {
                s.profiles.candidate = None;
                return false;
            };
            s.profiles.apps = apps;
        } else {
            if m.last
                .is_some_and(|t| t.elapsed() < Duration::from_millis(350))
            {
                return false;
            }
            let titles = (picking && TRIGGERS[m.kind].title())
                || (auto
                    && m.book
                        .rules
                        .iter()
                        .any(|r| r.conditions().any(|c| c.trigger.title())));
            s.profiles.last = Some(now);
            s.profiles.scan = std::thread::Builder::new()
                .name("profile-detection".into())
                .spawn(move || Apps::read(titles))
                .ok();
            tx.wake_after(Duration::from_millis(40));
            return false;
        }
    }
    if busy(s)
        || s.profiles.editing()
        || s.profiles.book.manual.is_some()
        || s.panel == PROFILES && s.profiles.building
        || s.scenes.choosing()
        || s.font_menu.is_open()
        || s.sensors.iter().any(rune_kit::ComboboxState::is_open)
        || s.lookup.menu.is_open()
        || s.keyboard_menu.is_open()
        || s.motion_menu.is_open()
    {
        s.profiles.candidate = None;
        return picking;
    }
    let book = &s.profiles.book;
    let held = (0..s.scenes.scenes.len()).any(|i| {
        let now = s.scenes.now[i];
        now.active
            && !now.late
            && s.scenes.scenes[i].screen.is_some()
            && !book.above(i, &s.profiles.apps)
    });
    if let Some(i) = s.profiles.ready(now, held) {
        switch(s, i, false);
        return true;
    }
    s.panel == PROFILES
}
