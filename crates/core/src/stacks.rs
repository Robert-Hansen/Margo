//! What is in front of a stack. Somebody chooses it, or a widget that has something to tell
//! comes forward and goes back when that is over.
use super::*;
use std::collections::HashMap;

#[derive(Default)]
struct State {
    /// What was in front before one came by itself.
    home: Option<usize>,
    /// Which one has something to tell.
    caller: Option<usize>,
}

/// By the number of the screen and the one of the stack.
#[derive(Default)]
pub struct Stacks(HashMap<(usize, u8), State>);

impl State {
    /// Which one comes to the front now. One that calls comes once, so that somebody can put
    /// another one in front of it.
    fn next(&mut self, front: usize, caller: Option<usize>) -> Option<usize> {
        let before = std::mem::replace(&mut self.caller, caller);
        let next = match caller {
            Some(_) if caller == before => None,
            Some(_) => {
                self.home.get_or_insert(front);
                caller
            }
            None => self.home.take(),
        };
        next.filter(|next| *next != front)
    }
}

/// Puts a widget in front because somebody wants to see it.
pub fn choose(s: &mut Deck, page: usize, i: usize) {
    let Some(item) = s.layouts.get(page).and_then(|list| list.get(i)).copied() else {
        return;
    };
    layout::bring(&mut s.layouts[page], i);
    if let Some(controller) = &s.controller {
        let (profile, name) = (s.profile, s.names[page]);
        controller.update(move |d, _| {
            let same = d.layouts.get(page).and_then(|list| list.get(i));
            let same = same.is_some_and(|r| (r.kind, r.id) == (item.kind, item.id));
            if d.profile == profile && d.names.get(page) == Some(&name) && same {
                choose(d, page, i)
            }
        });
        return;
    }
    if let Some(state) = s.stacks.0.get_mut(&(s.names[page], item.stack.number)) {
        state.home = None
    }
    save(s)
}

/// The one after or before the widget in front.
pub fn step(s: &mut Deck, page: usize, i: usize, by: isize) {
    let all = layout::members(&s.layouts[page], i);
    let at = all.iter().position(|&j| j == i).unwrap_or(0) as isize;
    if all.len() > 1 {
        choose(
            s,
            page,
            all[(at + by).rem_euclid(all.len() as isize) as usize],
        )
    }
}

/// Runs once a second on the controller. `calls` says how much a widget has to tell now.
pub fn follow(s: &mut Deck, calls: impl Fn(&Deck, &layout::Widget) -> Option<u8>) {
    let mut moves = Vec::new();
    let mut stacks = std::mem::take(&mut s.stacks.0);
    for (page, list) in s.layouts.iter().enumerate() {
        for (i, r) in list.iter().enumerate() {
            if !r.stacked() || r.stack.behind || r.stack.by_hand {
                continue;
            }
            let all = layout::members(list, i);
            let state = stacks.entry((s.names[page], r.stack.number)).or_default();
            // The screen may have changed meanwhile.
            state.home = state.home.filter(|home| all.contains(home));
            let caller = all
                .into_iter()
                .filter_map(|j| Some((calls(s, &list[j])?, std::cmp::Reverse(j))))
                .max()
                .map(|(_, j)| j.0);
            if let Some(next) = state.next(i, caller) {
                moves.push((page, next))
            }
        }
    }
    s.stacks.0 = stacks;
    for (page, i) in moves {
        layout::bring(&mut s.layouts[page], i)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_calls_comes_once_and_goes_back() {
        let mut state = State::default();
        assert_eq!(state.next(0, None), None);
        assert_eq!(state.next(0, Some(2)), Some(2));
        assert_eq!(state.next(2, Some(2)), None);
        // Something more important, and then both are over.
        assert_eq!(state.next(2, Some(1)), Some(1));
        assert_eq!(state.next(1, None), Some(0));
        assert_eq!(state.next(0, None), None);
    }

    #[test]
    fn what_somebody_chose_stays() {
        let mut state = State::default();
        assert_eq!(state.next(0, Some(2)), Some(2));
        state.home = None;
        assert_eq!(state.next(1, Some(2)), None);
        assert_eq!(state.next(1, None), None);
    }
}
