//! Widgets that share one place. One of them is in front, and the others rest behind it. They
//! stay in the list of their screen, so that saving, copying and undoing need not know of them.
use super::*;

/// The columns at the side of a stack, for the buttons that change the widget in front.
pub const RAIL: i32 = 2;
/// More of them would leave no room for a finger.
pub const MOST: usize = 6;
const NUMBER: u8 = 63;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Stack {
    /// Which stack of its screen it is in. Zero is none.
    pub number: u8,
    /// Another one is in front of it.
    pub behind: bool,
    /// Only somebody changes what is in front.
    pub by_hand: bool,
}

impl Stack {
    pub(super) fn encode(self) -> u8 {
        self.number | u8::from(self.behind) << 6 | u8::from(self.by_hand) << 7
    }

    pub(super) fn decode(n: u8) -> Self {
        Self {
            number: n & NUMBER,
            behind: n >> 6 & 1 == 1,
            by_hand: n >> 7 == 1,
        }
    }
}

impl Widget {
    pub fn stacked(self) -> bool {
        self.stack.number > 0
    }

    /// The same without the buttons at the side.
    pub fn inner(self) -> Self {
        if !self.stacked() {
            return self;
        }
        Self {
            w: self.w - RAIL,
            stack: Stack::default(),
            ..self
        }
    }
}

/// The widgets of a screen that can be seen.
pub fn seen(list: &[Widget]) -> impl Iterator<Item = &Widget> {
    list.iter().filter(|r| !r.stack.behind)
}

/// Whether two screens are the same, whatever is in front of their stacks.
pub fn same(a: &[Widget], b: &[Widget]) -> bool {
    let plain = |r: &Widget| {
        let mut r = *r;
        r.stack.behind = false;
        r
    };
    a.iter().map(plain).eq(b.iter().map(plain))
}

/// Every widget in the stack of this one, or it alone.
pub fn members(list: &[Widget], i: usize) -> Vec<usize> {
    match list.get(i) {
        Some(r) if r.stacked() => (0..list.len())
            .filter(|&j| list[j].stack.number == r.stack.number)
            .collect(),
        Some(_) => vec![i],
        None => Vec::new(),
    }
}

/// Puts this widget in front of the others in its stack.
pub fn bring(list: &mut [Widget], i: usize) {
    for j in members(list, i) {
        list[j].stack.behind = j != i
    }
}

/// Gives all widgets of a stack the place of the one in front. A stack of one is none.
pub fn settle(list: &mut [Widget]) {
    for i in 0..list.len() {
        if !list[i].stacked() {
            list[i].stack = Stack::default();
            continue;
        }
        let all = members(list, i);
        if all[0] != i {
            continue;
        }
        if all.len() == 1 {
            list[i].stack = Stack::default();
            list[i].constrain();
            continue;
        }
        let front = all.iter().find(|&&j| !list[j].stack.behind);
        let front = *front.unwrap_or(&i);
        let place = list[front];
        for j in all {
            list[j] = Widget {
                x: place.x,
                y: place.y,
                w: place.w,
                h: place.h,
                tall: place.tall,
                away: place.away,
                stack: Stack {
                    behind: j != front,
                    ..place.stack
                },
                ..list[j]
            }
        }
    }
}

/// Makes each stack so small that all of its widgets can be shown well.
pub(super) fn agree(list: &mut [Widget]) {
    for i in 0..list.len() {
        if !list[i].stacked() || list[i].stack.behind {
            continue;
        }
        let all = members(list, i);
        // What is less high may also have to be less wide.
        for _ in 0..2 {
            let least = |size: fn(Widget) -> i32| all.iter().map(|&j| size(list[j])).min();
            let (w, h) = (least(Widget::max_width), least(Widget::max_height));
            for &j in &all {
                list[j].w = list[j].w.min(w.unwrap_or(COLS));
                list[j].h = list[j].h.min(h.unwrap_or(COLS))
            }
        }
    }
}

/// Whether everything behind another widget can be shown at its size too.
pub fn sound(list: &[Widget]) -> bool {
    let mut next = list.to_vec();
    settle(&mut next);
    next.iter().all(|r| !r.stacked() || r.legal())
}

/// Whether a change leaves every stack a size that all of its widgets can have.
pub fn agreed(before: &[Widget], next: &[Widget]) -> bool {
    sound(next) || !sound(before)
}

/// The screen with one more widget at the place of another, in front of it. A little more width
/// is taken where there is some, and less where one of them cannot be so large.
pub fn put(list: &[Widget], i: usize, new: Widget) -> Option<(Vec<Widget>, usize)> {
    let old = *list.get(i)?;
    let mut next = list.to_vec();
    let all = members(list, i);
    if all.len() >= MOST {
        return None;
    }
    if !old.stacked() {
        let free = |n: &u8| list.iter().all(|r| r.stack.number != *n);
        next[i].stack.number = (1..=NUMBER).find(free)?;
    }
    next.push(Widget {
        stack: next[i].stack,
        ..new
    });
    let at = next.len() - 1;
    bring(&mut next, at);
    let others: Vec<_> = (0..list.len())
        .filter(|j| !all.contains(j))
        .map(|j| list[j])
        .collect();
    // To the right first, then to the left.
    let widths = (0..=RAIL).flat_map(|more| (0..=more).map(move |left| (more, left)));
    for (more, left) in widths {
        next[at] = Widget {
            x: old.x - left,
            y: old.y,
            w: old.w + more,
            h: old.h,
            tall: old.tall,
            away: None,
            ..next[at]
        };
        let free = others.iter().all(|b| !next[at].overlaps(*b));
        let inside = next[at].x >= 0 && next[at].x + next[at].w <= grid(old.tall).0;
        let mut all = next.clone();
        settle(&mut all);
        agree(&mut all);
        if free && inside && sound(&all) {
            return Some((all, at));
        }
    }
    None
}

/// Takes a widget out of its stack and away from the screen.
pub fn take(list: &[Widget], i: usize) -> Vec<Widget> {
    let mut next = list.to_vec();
    if i < next.len() {
        // The one after it comes to the front.
        let all = members(list, i);
        let at = all.iter().position(|&j| j == i).unwrap_or(0);
        if all.len() > 1 && !list[i].stack.behind {
            bring(&mut next, all[(at + 1) % all.len()])
        }
        next.remove(i);
    }
    settle(&mut next);
    next
}

#[cfg(test)]
mod tests {
    use super::*;

    fn three() -> Vec<Widget> {
        let list = vec![
            rect(kinds::WEATHER, 0, 0, 16, 6),
            rect(kinds::CLOCK_FACE, 20, 0, 16, 6),
        ];
        let (list, _) = put(&list, 0, rect(timers::KIND, 0, 0, 0, 0)).unwrap();
        put(&list, 0, rect(calendar::KIND, 0, 0, 0, 0)).unwrap().0
    }

    fn front(list: &[Widget]) -> usize {
        let all = members(list, 0);
        *all.iter().find(|&&i| !list[i].stack.behind).unwrap()
    }

    #[test]
    fn a_stack_takes_one_place() {
        let mut list = three();
        assert_eq!(members(&list, 0), [0, 2, 3]);
        assert_eq!((front(&list), seen(&list).count()), (3, 2));
        assert!(sound(&list));
        bring(&mut list, 0);
        assert_eq!(front(&list), 0);
        // All of them follow the one in front.
        list[0].place(0, 6);
        settle(&mut list);
        assert!([0, 2, 3].iter().all(|&i| list[i].y == 6));
        assert_eq!(list[1].y, 0);
    }

    #[test]
    fn the_last_one_is_no_stack() {
        let list = take(&three(), 3);
        assert_eq!(front(&list), 0);
        let list = take(&list, 0);
        assert_eq!(list.len(), 2);
        assert!(list.iter().all(|r| !r.stacked() && r.legal()));
    }

    #[test]
    fn a_file_keeps_stacks() {
        let mut list = three();
        for r in &mut list {
            r.stack.by_hand = r.stacked()
        }
        let mut bytes = Vec::new();
        encode(&vec![list.clone()], &mut bytes);
        assert_eq!(decode(&bytes), Some(vec![list.clone()]));
        // Nobody in front, as after a change by hand.
        for r in &mut list {
            r.stack.behind = r.stacked()
        }
        bytes.clear();
        encode(&vec![list], &mut bytes);
        assert_eq!(seen(&decode(&bytes).unwrap()[0]).count(), 2);
    }

    #[test]
    fn a_stack_turns_with_the_display() {
        let wide = three();
        let mut list = wide.clone();
        turn_list(&mut list, true);
        assert!(list.iter().all(|r| r.tall) && sound(&list));
        assert_eq!(seen(&list).count(), 2);
        turn_list(&mut list, false);
        let places = |list: &[Widget]| list.iter().map(|r| r.cells()).collect::<Vec<_>>();
        assert_eq!(places(&list), places(&wide));
    }

    #[test]
    fn a_widget_that_does_not_fit_is_not_taken() {
        let list = [rect(kinds::COIN, 0, 0, 4, 4)];
        assert!(put(&list, 0, rect(kinds::MIXER, 0, 0, 0, 0)).is_none());
    }
}
