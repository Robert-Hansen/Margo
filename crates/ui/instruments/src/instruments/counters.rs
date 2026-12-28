//! Widgets that count when somebody touches them.
use super::*;

pub fn scoreboard(p: &Part) -> El {
    let Part {
        s,
        id,
        width,
        height,
        u,
        c,
        white,
        ..
    } = *p;
    let state = p.state();
    let score = |i: usize| {
        col()
            .size((width - 12. * u) / 2., height - 91. * u)
            .center()
            .radius(18. * u)
            .fill(c.alpha(if state.scores[i] > state.scores[1 - i] {
                0.24
            } else {
                0.10
            }))
            .child(p.head([t!("counters-home"), t!("counters-away")][i]))
            .child(updates::value(
                s,
                id,
                i,
                state.scores[i].to_string(),
                50. * u,
                white,
            ))
    };
    let teams = row()
        .gap(12. * u)
        .child(p.action("home", score(0), |s, n| {
            s.scores[0] = (s.scores[0] + [1, 2, 3][n]).min(999)
        }))
        .child(p.action("away", score(1), |s, n| {
            s.scores[1] = (s.scores[1] + [1, 2, 3][n]).min(999)
        }));
    let hinted = !p.preview && s.sessions.hinted(id);
    let reset = p.button(
        if hinted {
            t!("common-hold-to-reset")
        } else {
            t!("common-reset")
        },
        250.,
    );
    p.card().child(teams).child(if p.preview {
        reset
    } else {
        // A whole game is gone too easily with one tap.
        flair::hold(
            gesture(reset, u, move |s| s.sessions.hint(id)),
            &format!("action-{id}-reset"),
            16. * u,
            move |s| {
                if let Some(v) = s.sessions.0.lock().unwrap().get_mut(&id) {
                    v.scores = [0; 2]
                }
                remember(s)
            },
        )
    })
}

pub fn tempo(p: &Part) -> El {
    let Part {
        n,
        width,
        height,
        u,
        c,
        ..
    } = *p;
    let state = p.state();
    let bpm = state
        .bpm([2, 4, 8][n])
        .or(state.tempo)
        .map_or("—".into(), |v| format!("{:.0}", v.min(999.)));
    p.action(
        "tempo",
        p.card()
            .size(width, height)
            .radius(15. * u)
            .fill(c.alpha(0.12))
            .child(p.head(t!("counters-bpm")))
            .child(p.main(bpm))
            .child(p.note(t!("counters-tap-beat").into())),
        |s, _| s.beat(Instant::now()),
    )
}

pub fn rest(p: &Part) -> El {
    let n = p.n;
    let state = p.state();
    let seconds = [30, 60, 120][n];
    let left = state.left(seconds, Local::now().timestamp_millis());
    let caption = if left == 0 {
        t!("timers-again")
    } else if state.until.is_some() {
        t!("common-cancel")
    } else {
        t!("common-start")
    };
    p.card()
        .child(p.head(t!("widgets-rest")))
        .child(p.main(format!("{:02}:{:02}", left / 60, left % 60)))
        .child(p.action("timer", p.button(caption, 180.), |s, n| {
            s.count_down([30, 60, 120][n], Local::now().timestamp_millis())
        }))
}
