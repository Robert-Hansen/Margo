use super::*;

pub fn gesture(el: El, u: f32, tap: impl Fn(&mut Deck) + 'static) -> El {
    let tap = std::rc::Rc::new(tap);
    let activate = tap.clone();
    swipe_gesture(
        el.role("button")
            .focusable(true)
            .on_key(move |s: &mut Deck, ev, tx| {
                if !tx.key_repeat()
                    && (ev.key == rune::Key::Enter
                        || matches!(&ev.key,rune::Key::Text(t) if t==" "))
                {
                    activate(s);
                    true
                } else {
                    false
                }
            })
            .cursor(rune::Cursor::Pointer)
            .hover(ink(0.6).alpha(0.12))
            .press(ink(0.55).alpha(0.28))
            .feedback(),
        u,
        move |s| tap(s),
    )
}

pub fn swipe_gesture(el: El, u: f32, tap: impl Fn(&mut Deck) + 'static) -> El {
    el.on_drag(move |s: &mut Deck, d, tx| page_drag(s, d, tx, u, &tap))
        .touch_drag_axis(true)
}

/// A finger that goes sideways changes the screen, one that stays taps.
pub fn page_drag(s: &mut Deck, d: &mut rune::Drag, tx: &mut Tx, u: f32, tap: &dyn Fn(&mut Deck)) {
    let width = s.swipe.width.get();
    let slop = (10. * u).clamp(7., 16.);
    d.data = d.data.max(d.dx.hypot(d.dy));
    let up = matches!(d.phase, rune::Phase::Up);
    if d.cancelled || d.escaped {
        s.swipe.position(s.page, 0., Some(0.));
        tx.live_only();
        return;
    }
    if d.data_xy[0] == 0. && d.data > slop {
        d.data_xy[0] = if d.dx.abs() > 1.35 * d.dy.abs() {
            1.
        } else {
            -1.
        }
    }
    if d.data_xy[0] == 1. && width > 0. {
        let x = d.dx.clamp(-width, width);
        if up {
            let vx = d.velocity[0].clamp(-width * 3., width * 3.);
            let flick = vx * x > 0. && vx.abs() > width * 0.42 && x.abs() > slop * 2.;
            let commit = x.abs() > width * 0.22 || flick;
            if commit {
                let dir = if x < 0. { 1 } else { s.layouts.len() - 1 };
                change_screen(s, (s.page + dir) % s.layouts.len());
            }
            let velocity = if commit == (vx * x > 0.) { vx } else { 0. };
            s.swipe.position(s.page, 0., Some(velocity));
        } else {
            s.swipe.position(s.page, x, None);
        }
        tx.live_only();
    } else if up && d.data <= slop && d.x >= 0. && d.y >= 0. && d.x <= d.w && d.y <= d.h {
        tap(s);
        if s.folder.open.is_some() || s.music.open {
            tx.motion(rune::Spring::new(0.35, 0.06));
            tx.animated()
        }
    }
}
