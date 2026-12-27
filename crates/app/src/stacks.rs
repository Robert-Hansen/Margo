//! Which widgets come forward by themselves, because they have something to tell now.
pub use margo_ui_settings::stacks::*;

use super::*;

/// So long before a timer rings it comes forward, in milliseconds.
const SOON: i64 = 60_000;

/// How much a widget has to tell. What cannot wait has the highest number.
fn calls(s: &Deck, r: &layout::Widget) -> Option<u8> {
    let links = || s.links.lock().unwrap();
    let (on, much) = match r.kind {
        kinds::UNIFI_ROOMS => (links().unifi.leak().is_some(), 9),
        kinds::UNIFI_BELL => (links().unifi.ringing().is_some(), 8),
        timers::KIND => {
            let soon = Local::now().timestamp_millis() + SOON;
            let mut all = timers::read(s, r.id).into_iter();
            (
                all.any(|t| !t.alarm && t.until.is_some_and(|at| at < soon)),
                7,
            )
        }
        kinds::AGENTS => (agents::waits(s), 6),
        calendar::KIND => (calendar::alert(s).is_some(), 5),
        kinds::RAIN => (rain::waits(s), 4),
        kinds::POWER => (power::waits(s), 3),
        voice::KIND => (s.voice.call.is_some(), 2),
        _ => return None,
    };
    on.then_some(much)
}

/// Runs once a second on the controller.
pub fn watch(s: &mut Deck) {
    if !s.access.viewer && !s.edit.busy() {
        follow(s, calls)
    }
}

/// The weather, and behind it a timer and a calendar.
pub fn scene(s: &mut Deck) {
    timers::scene(s);
    let of = |s: &Deck, kind| s.layouts[0].iter().find(|r| r.kind == kind).copied();
    let (timer, calendar) = (of(s, timers::KIND), of(s, calendar::KIND));
    let mut list = vec![
        layout::placed(kinds::CHECKLIST, 0, 1, 14, 10),
        layout::placed(kinds::WEATHER, 14, 1, 22, 10),
        layout::placed(kinds::CLOCK_FACE, 36, 1, 12, 10),
    ];
    for item in [timer, calendar].into_iter().flatten() {
        if let Some((next, _)) = layout::put(&list, 1, item) {
            list = next
        }
    }
    layout::bring(&mut list, 1);
    s.layouts[0] = list;
    s.page = 0
}

/// The timer rings soon and came forward.
pub fn timer_scene(s: &mut Deck) {
    scene(s);
    let Some(id) = s.layouts[0].iter().find(|r| r.kind == timers::KIND) else {
        return;
    };
    let id = id.id;
    let mut all = timers::read(s, id);
    all[0].until = Some(Local::now().timestamp_millis() + 42_000);
    all.truncate(3);
    timers::write(s, id, &all);
    follow(s, calls)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn front(s: &Deck) -> usize {
        let list = &s.layouts[0];
        let all = layout::members(list, 1);
        list[*all.iter().find(|&&i| !list[i].stack.behind).unwrap()].kind
    }

    fn show(scene: fn(&mut Deck)) -> rune::Runtime<Deck> {
        let mut s = init();
        scene(&mut s);
        let mut rt = rune::Runtime::new(s, overlay, (2560., 720.), rune::Env::new(true, 1.));
        rt.frame(0.);
        rt
    }

    fn finger(rt: &mut rune::Runtime<Deck>, at: f64, [x, y]: [f32; 2], [dx, dy]: [f32; 2]) {
        use rune::TouchPhase::*;

        rt.touch(1, Started, x, y, at);
        for i in 1..=8 {
            let part = i as f32 / 8.;
            rt.touch(1, Moved, x + dx * part, y + dy * part, at + 0.03 * i as f64);
            rt.frame(0.03);
        }
        rt.touch(1, Ended, x + dx, y + dy, at + 0.5);
        rt.frame(1.);
    }

    #[test]
    fn a_timer_comes_forward_and_goes_back() {
        let mut s = init();
        timer_scene(&mut s);
        assert_eq!(front(&s), timers::KIND);
        // Somebody looks at the weather, and it stays.
        choose(&mut s, 0, 1);
        follow(&mut s, calls);
        assert_eq!(front(&s), kinds::WEATHER);
        timer_scene(&mut s);
        follow(&mut s, |_, _| None);
        assert_eq!(front(&s), kinds::WEATHER);
    }

    #[test]
    fn a_widget_joins_another_and_leaves_again() {
        let mut s = init();
        scene(&mut s);
        prefs::beside(&mut s, 0);
        s.edit.choice.kind = kinds::CLOCK;
        let spots = layout::spots(&s);
        let spot = spots
            .iter()
            .find(|spot| matches!(spot.place, layout::Place::Beside(0)));
        let (list, at) = spot.map(|spot| (spot.list.clone(), spot.at)).unwrap();
        layout::commit(&mut s, list, at);
        assert_eq!(layout::members(&s.layouts[0], 0).len(), 2);
        assert_eq!(s.layouts[0][at].kind, kinds::CLOCK);
        // Its settings bring one forward, and a copy stands alone.
        layout::select(&mut s, 0);
        assert!(!s.layouts[0][0].stack.behind && s.layouts[0][at].stack.behind);
        layout::remove(&mut s, 0);
        assert!(!s.layouts[0][at - 1].stacked());
        layout::undo(&mut s);
        assert_eq!(layout::members(&s.layouts[0], 0).len(), 2);
    }

    #[test]
    fn a_stack_that_somebody_keeps_stays() {
        let mut s = init();
        scene(&mut s);
        s.layouts[0].iter_mut().for_each(|r| r.stack.by_hand = true);
        follow(&mut s, |_, r| (r.kind == timers::KIND).then_some(1));
        assert_eq!(front(&s), kinds::WEATHER);
    }

    #[test]
    fn buttons_and_a_swipe_change_the_widget() {
        let mut rt = show(scene);
        let timer = rt.state.layouts[0]
            .iter()
            .position(|r| r.kind == timers::KIND);
        testing::tap(&mut rt, &format!("stack-0-{}", timer.unwrap()));
        assert_eq!(front(&rt.state), timers::KIND);
        rt.frame(1.);
        testing::tap(&mut rt, "stack-0-1");
        rt.frame(1.);
        assert_eq!(front(&rt.state), kinds::WEATHER);
        finger(&mut rt, 1., [1100., 500.], [0., -240.]);
        assert_eq!(front(&rt.state), timers::KIND);
        // On the empty space of the widget too, and back.
        finger(&mut rt, 3., [1100., 300.], [0., 240.]);
        assert_eq!(front(&rt.state), kinds::WEATHER);
        // Sideways still changes the screen.
        let page = rt.state.page;
        finger(&mut rt, 5., [1500., 400.], [-900., 10.]);
        assert_ne!(rt.state.page, page);
    }
}
