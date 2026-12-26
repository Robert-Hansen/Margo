//! Rows that slide aside to show a delete button, and fold away when it is pressed.
use super::*;
use rune::{Phase, Spring};
use std::{cell::RefCell, rc::Rc};

/// How long a row takes to fold away before it is really gone.
pub const FOLD: Duration = Duration::from_millis(260);
type Act = Rc<dyn Fn(&mut Deck)>;

pub struct Leaving {
    at: Instant,
    act: Act,
    /// Whether it is on the display. Each window only takes out its own.
    display: bool,
}

pub struct Row {
    /// How far the row is moved aside, and how wide the button behind it is.
    pub aside: Live<[f32; 2]>,
    pub room: Live<f32>,
    /// What is left of its place in the list, from 1 to 0.
    pub place: Live<f32>,
    pub fade: Live<f32>,
    pub open: bool,
    pub gone: Option<Leaving>,
}

impl Default for Row {
    fn default() -> Self {
        Self {
            aside: Live::new([0., 0.]),
            room: Live::new(0.),
            place: Live::new(0.),
            fade: Live::new(1.),
            open: false,
            gone: None,
        }
    }
}

impl Row {
    pub fn slide(&self, x: f32, gap: f32, held: bool) {
        let room = (-x - gap).max(0.);
        if held {
            self.aside.snap([x, 0.]);
            self.room.snap(room);
        } else {
            self.aside.set([x, 0.]);
            self.room.set(room);
        }
    }
}

thread_local! {static ROWS: RefCell<HashMap<String, Row>> = RefCell::default();}

pub fn with<T>(key: &str, act: impl FnOnce(&mut Row) -> T) -> T {
    ROWS.with_borrow_mut(|all| {
        if !all.contains_key(key) {
            all.insert(key.into(), Row::default());
        }
        act(all.get_mut(key).unwrap())
    })
}

/// Closes `key`. False if it was not open.
pub fn shut(key: &str) -> bool {
    with(key, |r| {
        r.slide(0., 0., false);
        std::mem::take(&mut r.open)
    })
}

/// Which way a list closes the gap.
#[derive(Clone, Copy, PartialEq)]
pub enum Fold {
    Up,
    Left,
}

pub struct Swipe {
    pub key: String,
    pub size: [f32; 2],
    pub radius: f32,
    pub u: f32,
    pub fold: Fold,
    /// The space to the next one, which goes away as well.
    pub gap: f32,
    /// Swiping to the right goes on to change the screen.
    pub screens: bool,
}

impl Swipe {
    /// `face` slides to the left. `tap` is what a tap on it does, unless it handles that.
    pub fn row(
        self,
        face: El,
        tap: Option<Box<dyn Fn(&mut Deck)>>,
        name: &str,
        delete: impl Fn(&mut Deck) + 'static,
    ) -> El {
        let Self {
            key,
            size: [w, h],
            radius,
            u,
            fold,
            gap,
            screens,
        } = self;
        let open = (112. * u).min(w * 0.6);
        let space = 8. * u;
        let along = gap + if fold == Fold::Up { h } else { w };
        let (aside, room, place, fade, leaving) = with(&key, |r| {
            if r.gone.is_none() {
                r.place.snap(along);
            }
            let lives = (r.aside.clone(), r.room.clone(), r.place.clone());
            (lives.0, lives.1, lives.2, r.fade.clone(), r.gone.is_some())
        });
        if let Some(t) = posed() {
            // A picture for a check: halfway open.
            aside.snap([-(open + space) * t.min(1.), 0.]);
            room.snap(open * t.min(1.));
        }
        let settle = Spring::new(0.3, 0.12);
        let red = oklcha(0.58, 0.2, 25., 1.);
        let (press, key_delete, drag, enter) = (key.clone(), key.clone(), key.clone(), key.clone());
        let delete: Act = Rc::new(delete);
        let again = delete.clone();
        let button = el()
            .pin(None, Some(0.), Some(0.), None)
            .live_width(room.smooth(settle))
            .h(h)
            .center()
            .radius(radius)
            .clip_rounded(radius)
            .fill(red)
            .role("button")
            .label(t!("common-delete-name", name = name))
            .cursor(rune::Cursor::Pointer)
            .press(oklcha(0.4, 0.15, 25., 0.6))
            .child(icons::symbol("trash", 30. * u, Color::WHITE))
            .key(format!("{key}-delete"))
            .on_press(move |s: &mut Deck, tx: &mut Tx| leave(s, &press, delete.clone(), tx));
        let tap: Option<Act> = tap.map(Rc::from);
        let activate = tap.clone();
        let taps = tap.is_some();
        let mut face = face
            .live_offset(aside.smooth(settle))
            .claims_drag_axis(true)
            .on_drag(move |s: &mut Deck, d, tx| {
                let up = matches!(d.phase, Phase::Up);
                let far = d.dx.hypot(d.dy) > (10. * u).clamp(7., 16.);
                let was = with(&drag, |r| r.open);
                if d.data_xy[1] == 0. && far {
                    let across = d.dx.abs() > 1.35 * d.dy.abs();
                    d.data_xy[1] = if across && (d.dx < 0. || was) { 2. } else { 1. }
                }
                if d.data_xy[1] == 2. {
                    let rest = |open_now: bool| if open_now { -open - space } else { 0. };
                    let x = rest(was) + d.dx;
                    // It can be pulled further, but ever less.
                    let end = rest(true);
                    let x = if x < end {
                        end - (end - x) * 0.25
                    } else {
                        x.min(0.)
                    };
                    if d.cancelled || d.escaped {
                        with(&drag, |r| r.slide(rest(was), space, false))
                    } else if up {
                        let flick = d.velocity[0];
                        let now = flick < -500. * u || flick < 500. * u && x < end * 0.5;
                        if now {
                            close_others(&drag)
                        }
                        with(&drag, |r| {
                            r.open = now;
                            r.slide(rest(now), space, false)
                        })
                    } else {
                        with(&drag, |r| r.slide(x, space, true))
                    }
                    tx.live_only();
                    return;
                }
                if up && !far && was && tap.is_some() {
                    shut(&drag);
                    tx.live_only();
                    return;
                }
                if screens {
                    page_drag(s, d, tx, u, &|s| {
                        if let Some(tap) = &tap {
                            tap(s)
                        }
                    })
                } else if up
                    && !far
                    && let Some(tap) = &tap
                {
                    tap(s)
                }
            })
            .on_key(move |s: &mut Deck, ev, tx| {
                if tx.key_repeat() {
                    return false;
                }
                match (&ev.key, &activate) {
                    (rune::Key::Delete, _) => leave(s, &key_delete, again.clone(), tx),
                    (rune::Key::Enter, Some(tap)) => tap(s),
                    (rune::Key::Text(t), Some(tap)) if t == " " => tap(s),
                    _ => return false,
                }
                true
            })
            .role("button")
            .focusable(true)
            .cursor(rune::Cursor::Pointer)
            .key(enter);
        if taps {
            face = face
                .radius(radius)
                .hover(ink(0.6).alpha(0.12))
                .press(ink(0.55).alpha(0.28))
                .feedback()
        }
        if !screens {
            face = face.touch_drag_axis(true)
        }
        // It never slides out of its place, into what is beside it.
        let all = el()
            .size(w, h)
            .clip_rounded(radius)
            .child(button)
            .child(face);
        let quick = Spring::new(0.22, 0.);
        let holder = el()
            .live_opacity(fade.smooth(Spring::new(0.16, 0.)))
            .child(all);
        let holder = match fold {
            Fold::Up => holder.w(w).live_height(place.smooth(quick)),
            Fold::Left => holder.h(h).live_width(place.smooth(quick)),
        };
        if leaving {
            holder.clip_y().inert()
        } else {
            holder
        }
    }
}

fn close_others(key: &str) {
    ROWS.with_borrow_mut(|all| {
        for (_, r) in all.iter_mut().filter(|(k, r)| r.open && *k != key) {
            r.open = false;
            r.slide(0., 0., false)
        }
    })
}

fn leave(s: &mut Deck, key: &str, act: Act, tx: &mut Tx) {
    if s.chart_settings.still {
        ROWS.with_borrow_mut(|all| all.remove(key));
        act(s);
        return;
    }
    with(key, |r| {
        if r.gone.is_none() {
            r.place.set(0.);
            r.fade.set(0.);
            r.gone = Some(Leaving {
                at: Instant::now(),
                act,
                display: s.controller.is_some(),
            })
        }
    });
    tx.wake_after(FOLD)
}

/// Takes what has folded away out of its list.
pub fn settle(s: &mut Deck, tx: &mut Tx) -> bool {
    let mut next = None;
    let done: Vec<Act> = ROWS.with_borrow_mut(|all| {
        let mut done = Vec::new();
        all.retain(|_, r| {
            let Some(gone) = r
                .gone
                .as_ref()
                .filter(|g| g.display == s.controller.is_some())
            else {
                return true;
            };
            let left = FOLD.saturating_sub(gone.at.elapsed());
            if left.is_zero() {
                done.push(gone.act.clone());
                return false;
            }
            next = Some(next.map_or(left, |n: Duration| n.min(left)));
            true
        });
        if !done.is_empty() {
            // The rows are counted, so the others have new names now.
            all.retain(|_, r| r.gone.is_some())
        }
        done
    });
    if let Some(left) = next {
        tx.wake_after(left)
    }
    for act in &done {
        act(s)
    }
    if !done.is_empty() {
        // The list already closed the gap.
        tx.instant()
    }
    !done.is_empty()
}
