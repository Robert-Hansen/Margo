//! A calendar with one month, which can be turned.
use super::*;
use chrono::{Datelike, Months, NaiveDate};
use dashboard::typeface;

/// The first day of a month so many months from this one.
fn first(today: NaiveDate, by: i32) -> NaiveDate {
    let first = today.with_day(1).unwrap();
    let count = Months::new(by.unsigned_abs());
    let there = if by < 0 {
        first.checked_sub_months(count)
    } else {
        first.checked_add_months(count)
    };
    there.unwrap_or(first)
}

pub fn draw(s: &Deck, id: u64, card: El, u: f32, preview: bool) -> El {
    let today = themes::clock().date_naive();
    let state = s.sessions.0.lock().unwrap().get(&id).cloned();
    let by = state.map_or(0, |v| v.months());
    let month = first(today, by);
    let start = month - chrono::Duration::days(month.weekday().num_days_from_monday().into());
    let red = tint(s);
    let name = if by == 0 {
        month.written("%B")
    } else {
        month.written(t!("dates-month-year"))
    };
    let mut head = row().w(276. * u).center_y().justify_between();
    head = head
        .child(icons::symbol("left", 22. * u, ink(0.7)))
        .child(typeface(name.to_uppercase(), 19. * u, 700., red))
        .child(icons::symbol("right", 22. * u, ink(0.7)));
    let mut names = row();
    for name in t!("dates-letters").split(' ') {
        let name = typeface(name, 16. * u, 600., ink(0.69));
        names = names.child(el().size(40. * u, 24. * u).center().child(name))
    }
    let mut grid = col().center().gap(2. * u).child(head).child(names);
    for week in 0..6 {
        let mut line = row();
        for day in 0..7 {
            let date = start + chrono::Duration::days(week * 7 + day);
            let mut cell = el().size(40. * u, 30. * u).center();
            if date.month() == month.month() {
                let now = date == today;
                let mut dot = el().size(30. * u, 30. * u).radius(15. * u).center();
                if now {
                    dot = dot.fill(red)
                }
                let color = ink(if now { 0.15 } else { 0.99 });
                let number = typeface(date.day().to_string(), 18. * u, 610., color);
                cell = cell.child(dot.child(number))
            }
            line = line.child(cell)
        }
        grid = grid.child(line)
    }
    if preview {
        return card.child(grid);
    }
    // The arrows are small, so each half of the page turns it.
    let half = |step: i32, name: &str| {
        let face = el()
            .size(150. * u, 270. * u)
            .radius(18. * u)
            .label(name.to_owned());
        gesture(face, u, move |s| {
            let mut all = s.sessions.0.lock().unwrap();
            let state = all.entry(id).or_default();
            state.month = Some((state.months() + step, Instant::now()))
        })
        .key(format!("month-{step}-{id}"))
    };
    let halves = row()
        .child(half(-1, t!("calendar-previous-month")))
        .child(half(1, t!("calendar-next-month")));
    card.child(
        el().center().child(halves).child(
            // The days lie over the halves, but let the finger through.
            el().absolute(0., 0.)
                .size(300. * u, 270. * u)
                .center()
                .child(grid),
        ),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn months_go_over_the_end_of_a_year() {
        let day = |y, m, d| NaiveDate::from_ymd_opt(y, m, d).unwrap();
        let today = day(2026, 12, 31);
        assert_eq!(first(today, 0), day(2026, 12, 1));
        assert_eq!(first(today, 2), day(2027, 2, 1));
        assert_eq!(first(today, -12), day(2025, 12, 1));
    }
}
