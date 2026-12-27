//! The hours after now.
use super::*;

/// The least height of an hour, and the most.
const ROW: f32 = 56.;
const HIGH: f32 = 80.;

fn glyph(hour: &Hour) -> &'static str {
    match hour.code {
        // There is no picture for snow, and rain would be wrong.
        code if snows(code) => "cloud",
        0 if hour.day => "sun",
        0 => "moon",
        1..=48 => "cloud",
        _ => "rain",
    }
}

impl View<'_> {
    pub fn hours(&self, p: &mut Pen, [x, y, w, h]: [f32; 4], all: &[&Hour]) {
        let count = ((h / ROW).floor() as usize).clamp(1, all.len());
        let step = (h / count as f32).min(HIGH);
        let top = y + (h - step * count as f32) / 2.;
        let times = pen::width("00:00", 26.) + 8.;
        let degrees = |hour: &Hour| {
            let warm = if self.s.options.fahrenheit {
                hour.temp * 1.8 + 32.
            } else {
                hour.temp
            };
            // As a whole number, so that there is no minus before a zero.
            format!("{}°", warm.round() as i32)
        };
        let shown = &all[..count];
        let wide = shown.iter().map(|h| pen::width(&degrees(h), 30.));
        let wide = wide.fold(0., f32::max) + 6.;
        for (i, hour) in shown.iter().enumerate() {
            let y = top + i as f32 * step;
            p.text([x, y, times, step], &clock(hour.at), 26., dim());
            let mut left = x + times + 14.;
            p.symbol([left, y + (step - 34.) / 2.], 34., glyph(hour), ink(1.));
            left += 48.;
            let (amount, color) = if hour.mm < DRY {
                (t!("weather-rain-dry").to_string(), dim())
            } else {
                let amount = language::decimal(hour.mm, 1);
                (t!("weather-rain-mm", amount = amount), ink(1.))
            };
            p.text([left, y, wide, step], &degrees(hour), 30., ink(1.));
            left += wide + 10.;
            p.right([left, y, x + w - left, step], &amount, 26., color)
        }
    }
}
