//! Numbers whose digits roll into place, like the counter in a car.
use super::*;
use rune::TextStyle;

pub const ROLL: f32 = 0.38;
/// Each digit starts a little later than the one to its right.
pub const LATER: f32 = 0.045;

pub struct Shown {
    pub now: String,
    pub old: String,
    pub at: Option<Instant>,
    pub seen: Instant,
}

pub static SHOWN: Mutex<Option<HashMap<String, Shown>>> = Mutex::new(None);

/// The text that was there before, and how long ago it changed.
pub fn before(key: &str, v: &str, quiet: bool) -> Option<(String, f32)> {
    if !motion::lively() {
        return None;
    }
    if let Some(t) = posed() {
        let next = |c: char| {
            c.to_digit(10)
                .map_or(c, |d| ((d + 1) % 10 + 48) as u8 as char)
        };
        return Some((v.chars().map(next).collect(), t));
    }
    // The preview is small and draws the whole window along, so there numbers simply change.
    if motion::here() == motion::Place::Window as usize {
        return None;
    }
    let now = Instant::now();
    let mut all = SHOWN.lock().unwrap();
    let all = all.get_or_insert_default();
    all.retain(|_, m| now.duration_since(m.seen) < Duration::from_secs(3));
    let key = format!("{}{key}", motion::here());
    let shown = all.entry(key).or_insert_with(|| Shown {
        now: v.into(),
        old: v.into(),
        at: None,
        seen: now,
    });
    shown.seen = now;
    if shown.now != v {
        shown.old = std::mem::replace(&mut shown.now, v.into());
        shown.at = (!quiet).then_some(now)
    }
    Some((shown.old.clone(), shown.at?.elapsed().as_secs_f32()))
}

pub fn number(v: &str) -> f64 {
    let plain: String = v.chars().filter(char::is_ascii_digit).collect();
    plain.parse().unwrap_or(0.)
}

/// `v` as text. Digits that changed roll in, up when it grew and down when it fell. A `quiet`
/// change is only noted, for a number that a finger is moving.
pub fn roll(key: &str, v: impl Into<String>, font: TextStyle, c: Color, quiet: bool) -> El {
    let v = v.into();
    let plain = |v: String| text(v).font(font).color(c);
    let count = v.chars().count();
    let end = ROLL + LATER * count as f32;
    let Some((old, t)) = before(key, &v, quiet).filter(|(old, t)| {
        let digits = |t: &str| t.bytes().any(|b| b.is_ascii_digit());
        *t < end && *old != v && digits(old) && digits(&v)
    }) else {
        return plain(v);
    };
    let measure = |t: &str| rune_text::measure(t, &[], font, None);
    let (w, h) = measure(&v);
    let up = if number(&v) >= number(&old) { 1. } else { -1. };
    let old: Vec<char> = old.chars().rev().collect();
    // Slanted digits reach out at the sides, so there is room for them.
    let side = h * 0.3;
    let edge = h * 0.12;
    let mut body = el()
        .absolute(-side, 0.)
        .size(w + 2. * side, h)
        .clip_fade(0., edge, 0., edge);
    let mut lanes = Vec::new();
    let mut start = 0.;
    for (i, (at, new)) in v.char_indices().enumerate() {
        let stop = measure(&v[..at + new.len_utf8()]).0;
        let place = count - 1 - i;
        let was = old.get(place).copied();
        let piece = |ch: char| plain(ch.to_string()).absolute(side + start, 0.);
        if was == Some(new) {
            body = body.child(piece(new));
        } else {
            let far = [0., up * h];
            let (come, go) = (Live::new(far), Live::new([0., 0.]));
            body = body.child(piece(new).live_offset(&come));
            if let Some(was) = was {
                body = body.child(piece(was).live_offset(&go));
            }
            lanes.push((place as f32 * LATER, come, go));
        }
        start = stop;
    }
    let time = clock(t);
    let turn = move || {
        let t = time();
        for (wait, come, go) in &lanes {
            let left = (1. - ((t - wait) / ROLL).clamp(0., 1.)).powi(3);
            come.set([0., up * h * left]);
            go.set([0., up * h * (left - 1.)]);
        }
        t < end
    };
    // The places are right from the first picture on, not only from the second.
    turn();
    el().size(w, h)
        .child(body)
        .child(motion::brief(move |_, shape| (shape, turn())))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_new_number_rolls() {
        motion::enter(motion::Place::Display, false);
        assert!(before("roll-test", "41", false).is_none());
        assert!(before("roll-test", "41", false).is_none());
        assert_eq!(before("roll-test", "42", false).unwrap().0, "41");
        assert_eq!(before("roll-test", "42", false).unwrap().0, "41");
        assert!(before("roll-test", "50", true).is_none());
        assert_eq!(before("roll-test", "51", false).unwrap().0, "50");
    }
}
