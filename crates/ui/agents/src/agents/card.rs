//! A question on the card at the side of the display, for when no widget shows it.
use super::*;
use needs::Need;

/// The questions that no widget shows now. `covered` says whether something hides the widgets.
pub fn need(s: &Deck, covered: bool) -> Vec<Need> {
    let on = |page: &Vec<layout::Widget>| page.iter().any(|r| r.kind == kinds::AGENTS);
    let here = s.layouts.get(s.page).is_some_and(on) && !covered;
    if here || !s.strip.agents || s.access.viewer {
        return Vec::new();
    }
    let a = s.agents.lock().unwrap();
    let one = |ask: &Ask| {
        let name = a.session(&ask.session).map_or("", |s| &s.name);
        let words = [
            t!("agents-asks", name = name),
            ask::question(ask.act).to_owned(),
        ];
        let mut need = Need::new(format!("agent-{}", ask.id), "ask", words);
        let id = ask.id;
        need.own = Some(Box::new(move |s, p, top| draw(s, p, top, id)));
        need
    };
    a.asks.iter().map(one).collect()
}

/// All of the question, and the answers.
fn draw(s: &Deck, p: &mut Pen, top: f32, id: u64) {
    let mut agents = s.agents.lock().unwrap();
    let view = View {
        a: &agents,
        sheet: Sheet::new(s, CARD, false),
        asked: Cell::new(None),
    };
    if let Some(ask) = agents.asks.iter().find(|a| a.id == id) {
        view.ask(p, top, ask)
    }
    let asked = view.asked.get();
    agents.show(CARD, asked)
}
