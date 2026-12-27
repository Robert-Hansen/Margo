//! Gathers all that needs somebody, for the card at the side of the display.
use super::*;

/// All that needs somebody now. `whole` says whether a page takes the place of the widgets.
pub fn all(s: &Deck, whole: bool) -> Vec<needs::Need> {
    let mut all = unifi::needs(s);
    all.extend(timers::need(s));
    all.extend(calendar::need(s));
    let later = [scenes::need(s), rain::need(s), power::need(s)];
    // While something else is on the card, no widget can answer.
    let covered = whole || !all.is_empty() || later.iter().any(Option::is_some);
    all.extend(agents::need(s, covered));
    all.extend(later.into_iter().flatten());
    all
}

#[cfg(test)]
mod tests {
    use super::*;

    type Rt = rune::Runtime<Deck>;

    fn show(scene: fn(&mut Deck)) -> Rt {
        let mut s = init();
        scene(&mut s);
        let mut rt = rune::Runtime::new(s, overlay, (2560., 720.), rune::Env::new(true, 1.));
        rt.frame(0.);
        rt
    }

    fn asks(rt: &Rt) -> usize {
        rt.state.agents.lock().unwrap().asks.len()
    }

    fn tap(rt: &mut Rt, key: &str) {
        rt.state.needs.settle();
        testing::tap(rt, key);
        rt.frame(1.);
    }

    fn on_card(key: &str) -> String {
        format!("{key}-{}", agents::CARD)
    }

    /// So long an agent wants a question to be there before it is answered.
    fn wait() {
        std::thread::sleep(std::time::Duration::from_millis(700))
    }

    #[test]
    fn an_agent_asks_on_another_screen_and_rain_waits() {
        let mut rt = show(previews::needs_scene);
        let allow = on_card("agents-allow");
        assert!(rt.find(&allow).is_some() && rt.find("rain-dismiss").is_none());
        // A finger that was on its way to a widget allows nothing.
        testing::tap(&mut rt, &allow);
        assert_eq!(asks(&rt), 1);
        wait();
        testing::tap(&mut rt, &allow);
        assert_eq!(asks(&rt), 0);
        rt.frame(1.);
        assert!(rt.find(&allow).is_none());
        tap(&mut rt, "rain-dismiss");
        assert!(rt.find("need").is_none());
    }

    #[test]
    fn somebody_looks_at_the_next_one_first() {
        let mut rt = show(previews::needs_scene);
        let deny = on_card("agents-deny");
        tap(&mut rt, "need-next");
        assert!(rt.find("rain-dismiss").is_some() && rt.find(&deny).is_none());
        // What was off the card counts as new when it is back.
        wait();
        tap(&mut rt, "need-next");
        testing::tap(&mut rt, &deny);
        assert_eq!(asks(&rt), 1);
        testing::tap(&mut rt, &on_card("agents-leave"));
        assert_eq!(asks(&rt), 0);
    }

    #[test]
    fn a_widget_in_view_asks_by_itself() {
        let mut rt = show(previews::needs_scene);
        tap(&mut rt, "need-next");
        tap(&mut rt, "rain-dismiss");
        assert!(rt.find("need").is_some());
        rt.update(|s, _| s.page = 1);
        rt.frame(2.);
        assert!(rt.find("need").is_none());
    }

    #[test]
    fn agents_ask_on_other_screens_only_when_they_may() {
        let mut rt = show(previews::needs_scene);
        rt.update(|s, _| s.strip.agents = false);
        rt.frame(1.);
        assert!(rt.find("rain-dismiss").is_some() && rt.find("need-next").is_none());
        rt.state.active = true;
        agents::watch(&rt.state);
        assert_eq!(asks(&rt), 0, "the terminal asks");
    }

    #[test]
    fn a_page_in_front_hides_the_widget_but_not_the_card() {
        let mut rt = show(previews::needs_scene);
        rt.state.active = true;
        agents::watch(&rt.state);
        rt.update(|s, _| {
            s.page = 1;
            s.music.open = true
        });
        rt.frame(1.);
        assert!(rt.find(&on_card("agents-allow")).is_some());
        assert_eq!(asks(&rt), 1);
    }
}
