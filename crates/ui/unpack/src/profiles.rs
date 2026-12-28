//! What it takes to have another profile in use.
pub use margo_ui_board::profiles::*;

use super::*;

pub const BOOK: &str = "profiles.json";

pub fn commit(s: &mut Deck, book: Book) -> bool {
    if s.access.viewer
        || s.profiles.read_only
        || (stored()
            && serde_json::to_vec_pretty(&book)
                .map_err(io::Error::other)
                .and_then(|b| write(0, BOOK, &b))
                .is_err())
    {
        s.status = t!("profiles-not-saved").into();
        return false;
    }
    s.profiles.scan = None;
    s.profiles.last = None;
    access::audit(s, "save profiles and rules", book.profiles.len());
    s.profiles.book = book;
    s.profiles.candidate = None;
    startup::refresh_menu(s);
    s.status.clear();
    true
}

pub fn available(id: u64) -> bool {
    !stored() || fs::read(file(id, "layout.bin")).is_ok_and(|bytes| layout_file_ok(&bytes))
}

pub fn activate(s: &mut Deck, i: usize) {
    let same = unpack::can_undo(s);
    let id = s.profiles.book.profiles[i].id;
    let mut next = init_profile(id);
    next.profiles = std::mem::take(&mut s.profiles);
    next.profiles.current = i;
    next.profiles.candidate = None;
    next.profiles.target = i;
    reset_rule(&mut next.profiles);
    next.profiles.pattern = Default::default();
    next.panel = if (2..SETUP).contains(&s.panel) {
        2
    } else {
        s.panel
    };
    next.selected = s.selected;
    next.displays = std::mem::take(&mut s.displays);
    next.tall = s.tall;
    layout::follow(&mut next);
    next.access = s.access.clone();
    next.commands = std::mem::take(&mut s.commands);
    next.notices = std::mem::take(&mut s.notices);
    next.release = std::mem::take(&mut s.release);
    next.support = std::mem::take(&mut s.support);
    next.display_titles = std::mem::take(&mut s.display_titles);
    next.setup = std::mem::take(&mut s.setup);
    // The window stays as it is, so nobody tells again where these lie in it.
    next.edit.bounds = s.edit.bounds;
    (next.sidebar.bounds, next.sidebar.offset) = (s.sidebar.bounds, s.sidebar.offset);
    next.theming.offset = s.theming.offset;
    next.output = s.output.take();
    next.identify = std::mem::take(&mut s.identify);
    next.active = s.active;
    next.history = s.history;
    // The display holds on to its copies of these.
    next.music_delay = s.music_delay.clone();
    next.bells = s.bells.clone();
    next.rain = s.rain.clone();
    next.power = s.power.clone();
    next.lag = s.lag.clone();
    next.race = s.race.clone();
    next.own = s.own.clone();
    next.links = s.links.clone();
    next.agents = s.agents.clone();
    next.messages = s.messages.clone();
    next.day = s.day.clone();
    next.link_form = std::mem::take(&mut s.link_form);
    next.backup = std::mem::take(&mut s.backup);
    let undo = next.backup.undo.take().filter(|_| same);
    next.scenes = std::mem::take(&mut s.scenes);
    next.strip.forced = s.strip.forced;
    next.activity = std::mem::take(&mut s.activity);
    *s = next;
    startup::refresh_menu(s);
    sync(s);
    // A rule can switch at any time. Only screens belong to the profile that was left.
    if let Some((undo, _)) = undo
        && !matches!(undo, backup::Undo::Screens(_))
    {
        unpack::remember(s, undo)
    }
}

pub fn reset_rule(m: &mut Manager) {
    m.delete_rule = None;
    m.pattern = Default::default();
    m.edit = None;
    m.other_conditions.clear();
    m.active_condition = 0;
    m.any = false;
    m.mode = MatchMode::Contains;
    m.mode_open = false;
    m.trigger_open = false;
    m.kind = 0;
    m.building = false;
    m.dest.close();
    m.picker.close()
}
