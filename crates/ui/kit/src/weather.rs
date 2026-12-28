//! What the widgets show while there is no weather, and when it is an old one.
use super::*;
use chrono::TimeZone;

/// Older readings than this say so, in seconds.
const OLD: i64 = 30 * 60;

/// Two lines that wait, in the middle of a widget.
pub fn waiting(w: f32, u: f32) -> El {
    col()
        .center()
        .gap(14. * u)
        .child(flair::bone(w * 0.7, 30. * u, 0.))
        .child(flair::bone(w * 0.45, 18. * u, 0.3))
}

/// In the place of the weather, or of the air: why there is none.
pub fn missing(s: &Deck, air: bool, size: f32, w: f32, u: f32) -> El {
    let text = if s.data.city.is_empty() {
        t!("weather-choose-city")
    } else if s.data.silent[usize::from(air)] {
        t!("weather-silent")
    } else {
        return waiting(w, u);
    };
    label(text, size, ink(0.78))
}

/// When the weather, or the air, was read, if that is long ago.
pub fn from(s: &Deck, air: bool) -> Option<String> {
    let at = s.data.sky_at[usize::from(air)]?;
    let old = chrono::Local::now().timestamp() - at > OLD;
    let at = chrono::Local.timestamp_opt(at, 0).earliest()?;
    let time = at.format(if s.options.twelve {
        "%I:%M %p"
    } else {
        "%H:%M"
    });
    old.then(|| t!("weather-from", time = time.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_old_weather_tells_its_time() {
        let mut s = init();
        assert_eq!(from(&s, false), None);
        let now = chrono::Local::now().timestamp();
        s.data.sky_at = [Some(now - 60), Some(now - 3600)];
        assert_eq!(from(&s, false), None);
        assert!(from(&s, true).is_some_and(|text| text.starts_with("From ")));
    }
}
