pub use margo_profiles::screens::*;

use super::*;

pub const ROW: f32 = 88.;

// Stable keys let Rune animate a screen into its new slot on release.
pub fn row_key(s: &Deck, p: usize) -> String {
    format!("nav{}", s.names[p] + 2)
}

/// Whether a row of a list in a room of this height is in view, or up to two rows from it. With
/// many screens, drawing all their pictures takes longer than a frame. True as long as nobody
/// knows the height.
pub fn near(top: f32, high: f32, offset: f32, room: f32) -> bool {
    room <= 0. || top + 3. * high > offset && top < offset + room + 2. * high
}

#[derive(Clone, Copy)]
pub struct Lift {
    pub from: usize,
    pub pointer: f32,
    pub grab: f32,
}

#[derive(Default)]
pub struct Sidebar {
    pub titles: Vec<String>,
    pub rename: Option<usize>,
    pub draft: rune::TextEdit,
    pub bounds: [f32; 4],
    pub offset: f32,
    pub drag: Option<Lift>,
}

pub fn reorder(s: &mut Deck, from: usize, to: usize) {
    if from == to {
        return;
    }
    let current = s.names[s.page];
    let id = s.names.remove(from);
    s.names.insert(to, id);
    let title = s.sidebar.titles.remove(from);
    s.sidebar.titles.insert(to, title);
    let list = s.layouts.remove(from);
    s.layouts.insert(to, list);
    s.edit.move_undo(from, to);
    s.page = s.names.iter().position(|v| *v == current).unwrap_or(to);
    if (2..SETUP).contains(&s.panel) {
        s.panel = s.page + 2
    }
    s.screen_hover = None;
    save(s);
    scenes::follow_screens(s, |page| {
        Some(if page == from {
            to
        } else if from < page && page <= to {
            page - 1
        } else if to <= page && page < from {
            page + 1
        } else {
            page
        })
    });
    if s.status.is_empty() {
        s.status = notices::done(t!("screens-moved"))
    }
}

impl Sidebar {
    pub fn new(titles: Vec<String>) -> Self {
        Self {
            titles,
            ..Default::default()
        }
    }

    pub fn dragging(&self) -> bool {
        self.drag.is_some()
    }

    // Work in content coordinates so edge scrolling moves the gap but keeps
    // the lifted row under the same point on the pointer.
    pub fn lifted_top(&self, drag: Lift) -> f32 {
        let local = drag.pointer - self.bounds[1] - drag.grab;
        local.clamp(0., (self.bounds[3] - ROW).max(0.)) + self.offset
    }

    pub fn target(&self, drag: Lift) -> usize {
        ((self.lifted_top(drag) / ROW).round() as usize).min(self.titles.len().saturating_sub(1))
    }

    /// Whether this row is in view, or near enough to come into it soon.
    pub fn shows(&self, p: usize) -> bool {
        self.drag.is_some_and(|d| d.from == p)
            || near(p as f32 * ROW, ROW, self.offset, self.bounds[3])
    }

    /// The same list for other screens. Where it lies is only told once.
    pub fn renew(&mut self, titles: Vec<String>) {
        *self = Self {
            bounds: self.bounds,
            offset: self.offset,
            ..Self::new(titles)
        }
    }

    pub fn viewport(list: El) -> El {
        list.on_layout(|s: &mut Deck, b| s.sidebar.bounds = b)
            .on_scroll_offset_state(|s: &mut Deck, pos, tx| {
                s.sidebar.offset = pos.offset[1];
                if s.sidebar.dragging() {
                    tx.animated();
                }
            })
    }

    pub fn poll(&self, tx: &mut Tx) {
        let Some(Lift { pointer: y, .. }) = self.drag else {
            return;
        };
        let [_, top, _, h] = self.bounds;
        let delta = if y < top + 16. {
            -7.
        } else if y > top + h - 16. {
            7.
        } else {
            return;
        };
        let next = (self.offset + delta).clamp(0., (self.titles.len() as f32 * ROW - h).max(0.));
        if (next - self.offset).abs() > 0.1 {
            tx.scroll_to_instant("screen-list", 0., next);
            tx.wake_after(Duration::from_millis(16));
        }
    }

    pub fn row(&self, mut entry: El, p: usize, selected: bool) -> El {
        if self.titles.len() < 2 {
            return entry;
        }
        entry = entry.motion(rune::Spring::new(0.21, 0.));
        let held = self.drag.is_some_and(|d| d.from == p);
        entry = flair::lift(entry, held, 0.6);
        let mut shift = 0.;
        if let Some(drag) = self.drag {
            let to = self.target(drag);
            if drag.from == p {
                shift = self.lifted_top(drag) - p as f32 * ROW;
                let fill = if selected { ui(0.42) } else { ui(0.36) };
                entry = entry
                    .raise()
                    .offset_motion(rune::Anim::INSTANT)
                    .opacity(0.94)
                    .fill(fill)
                    .border(1., ink(1.).alpha(0.16));
            } else if drag.from < p && p <= to {
                shift = -ROW;
            } else if to <= p && p < drag.from {
                shift = ROW;
            }
        }
        if let Some(drag) = self.drag
            && self.target(drag) == p
            && drag.from != p
        {
            entry = entry.child(
                el().absolute(0., if drag.from < p { ROW - 5. } else { 0. })
                    .w_full()
                    .h(2.)
                    .fill(controls::mark())
                    .inert(),
            )
        }
        entry
            .offset(0., shift)
            .cursor(if self.dragging() {
                rune::Cursor::Grabbing
            } else {
                rune::Cursor::Grab
            })
            .on_drag(move |s: &mut Deck, d, tx| {
                if d.cancelled || d.escaped {
                    s.sidebar.drag = None;
                    tx.animated();
                    return;
                }
                if d.dy.abs() < 5. && !s.sidebar.dragging() {
                    return;
                }
                let drag = Lift {
                    from: p,
                    pointer: d.window[1],
                    grab: d.start_y,
                };
                tx.animated();
                if matches!(d.phase, rune::Phase::Up) {
                    let to = s.sidebar.target(drag);
                    s.sidebar.drag = None;
                    reorder(s, p, to);
                    tx.scroll_into_view(row_key(s, to));
                } else {
                    s.sidebar.drag = Some(drag);
                    s.sidebar.poll(tx);
                }
            })
    }
}
