//! A display that stands upright. The grid turns with it, and every widget remembers its
//! place on both, so that turning the display back brings the old arrangement back.
use super::*;

const LONG: i32 = COLS;
const SHORT: i32 = ROWS;

/// Columns and rows of the grid.
pub fn grid(tall: bool) -> (i32, i32) {
    if tall { (SHORT, LONG) } else { (LONG, SHORT) }
}

/// The display that sizes are made for, in pixels.
pub fn shape(tall: bool) -> (f32, f32) {
    if tall { (720., 2560.) } else { (2560., 720.) }
}

/// The size of a display against 2560 by 720 pixels, whichever way it stands.
pub fn unit(w: f32, h: f32) -> f32 {
    (w.max(h) / 2560.).min(w.min(h) / 720.)
}

/// The limits of a widget on the tall grid, from those on the wide one.
pub fn upright([min_w, min_h, max_w, max_h]: [i32; 4]) -> [i32; 4] {
    let least = match min_w {
        ..=4 => min_w,
        5 => 4,
        6..=8 => 6,
        _ => SHORT,
    };
    // What may fill the height of a wide display is a list or a picture, and has use for more.
    let most = if max_h == SHORT {
        2 * SHORT
    } else {
        max_h * 9 / 8
    };
    [least, min_h, max_w.clamp(least, SHORT), most]
}

/// Whether nothing sticks out or covers something else. The limits do not matter here.
fn lies(r: Widget, list: &[Widget]) -> bool {
    let (cols, rows) = grid(r.tall);
    r.x >= 0
        && r.y >= 0
        && r.w > 0
        && r.h > 0
        && r.x + r.w <= cols
        && r.y + r.h <= rows
        && !list.iter().any(|b| r.overlaps(*b))
}

/// Whether a widget from a file can be shown.
pub fn readable(r: Widget, list: &[Widget]) -> bool {
    r.kind < DETAILS.len() && r.kind != kinds::EMPTY && lies(r, list)
}

/// The nearest free place for a widget of this size.
pub fn nearest_space(list: &[Widget], skip: Option<usize>, r: Widget) -> Option<Widget> {
    let (cols, rows) = grid(r.tall);
    (0..=rows - r.h)
        .flat_map(|y| (0..=cols - r.w).map(move |x| Widget { x, y, ..r }))
        .filter(|item| item.fits(list, skip))
        .min_by_key(|item| ((item.x - r.x) * 8).pow(2) + ((item.y - r.y) * 9).pow(2))
}

/// How much worse a widget looks at this size than at the one it had.
fn strain(old: Widget, w: i32, h: i32) -> f32 {
    let area = (w * h) as f32 / (old.w * old.h) as f32;
    let form = (w * old.h) as f32 / (h * old.w) as f32;
    area.ln().powi(2) + 0.3 * form.ln().powi(2)
}

/// `r` at a place on the grid that is asked for. It remembers the one it comes from.
fn over(r: Widget, tall: bool, [x, y, w, h]: [i32; 4]) -> Widget {
    let away = if r.tall == tall {
        r.away
    } else {
        Some([r.x, r.y, r.w, r.h])
    };
    Widget {
        x,
        y,
        w,
        h,
        tall,
        away,
        ..r
    }
}

/// A place from how far it is along the display, and across it.
fn place(tall: bool, along: i32, across: i32, deep: i32, part: i32) -> [i32; 4] {
    if tall {
        [across, along, part, deep]
    } else {
        [along, across, deep, part]
    }
}

/// How `n` widgets next to each other share the short side.
fn shares(n: i32, room: i32) -> Vec<Vec<i32>> {
    if n == 1 {
        return vec![vec![room]];
    }
    (3..=room - 3 * (n - 1))
        .flat_map(|a| {
            shares(n - 1, room - a)
                .into_iter()
                .map(move |rest| [vec![a], rest].concat())
        })
        .collect()
}

/// Lays out all widgets anew. A row goes across the short side of the display, and rows follow
/// each other along the long one.
fn arrange(list: &[Widget], order: &[usize], tall: bool) -> Option<Vec<Widget>> {
    // An even width can stand in the middle.
    let alone = [4, 6, 8, 10].map(|a| vec![a]);
    let rows: Vec<_> = (1..=4)
        .flat_map(|n| shares(n, SHORT))
        .chain(alone)
        .collect();
    let long = LONG as usize;
    // The least strain for the first `i` widgets in so much length, and the row it ends with.
    type Step = Option<(f32, usize, i32)>;
    let mut best: Vec<Vec<Step>> = vec![vec![None; long + 1]; list.len() + 1];
    best[0][0] = Some((0., 0, 0));
    for i in 0..list.len() {
        for (which, parts) in rows.iter().enumerate() {
            let Some(row) = order.get(i..i + parts.len()) else {
                continue;
            };
            for deep in 2..=LONG {
                // Room left beside a single one.
                let mut cost = 3. * (1. - parts.iter().sum::<i32>() as f32 / SHORT as f32);
                let fits = row.iter().zip(parts).all(|(&j, &part)| {
                    let at = place(tall, 0, 0, deep, part);
                    cost += strain(list[j], at[2], at[3]);
                    over(list[j], tall, at).legal()
                });
                if !fits {
                    continue;
                }
                for from in 0..=long - deep as usize {
                    let Some((before, ..)) = best[i][from] else {
                        continue;
                    };
                    let to = &mut best[i + parts.len()][from + deep as usize];
                    if to.is_none_or(|(old, ..)| before + cost < old) {
                        *to = Some((before + cost, which, deep))
                    }
                }
            }
        }
    }
    // Better a little larger than an empty end.
    let (mut end, _) = best[list.len()]
        .iter()
        .enumerate()
        .filter_map(|(end, step)| Some((end, (*step)?.0 + 0.2 * (long - end) as f32)))
        .min_by(|a, b| a.1.total_cmp(&b.1))?;
    let mut free = LONG - end as i32;
    let mut next = list.to_vec();
    let mut lines = Vec::new();
    let mut i = list.len();
    while i > 0 {
        let (_, which, deep) = best[i][end]?;
        let parts = &rows[which];
        i -= parts.len();
        end -= deep as usize;
        let mut across = (SHORT - parts.iter().sum::<i32>()) / 2;
        for (&j, &part) in order[i..].iter().zip(parts) {
            next[j] = over(list[j], tall, place(tall, end as i32, across, deep, part));
            across += part;
        }
        lines.push(i..i + parts.len());
    }
    // What is left goes between the rows, the same everywhere, and to both ends.
    let gap = free / (lines.len() as i32 + 1);
    free -= gap * (lines.len() as i32 + 1);
    for (n, line) in lines.into_iter().rev().enumerate() {
        let by = free / 2 + gap * (n as i32 + 1);
        for &j in &order[line] {
            *(if tall { &mut next[j].y } else { &mut next[j].x }) += by
        }
    }
    Some(next)
}

/// The same room for everyone, for more widgets than their limits allow.
fn even(list: &[Widget], order: &[usize], tall: bool) -> Vec<Widget> {
    let across = [2, 3, 4, 6, 12]
        .into_iter()
        .find(|n| list.len().div_ceil(*n) * (SHORT as usize / n) <= LONG as usize)
        .unwrap_or(12);
    let part = SHORT / across as i32;
    let deep = (LONG / list.len().div_ceil(across) as i32).max(1);
    let mut next = list.to_vec();
    for (n, &j) in order.iter().enumerate() {
        let (along, beside) = ((n / across) as i32 * deep, (n % across) as i32 * part);
        next[j] = over(list[j], tall, place(tall, along, beside, deep, part))
    }
    next
}

/// A place for a widget among those that have theirs already.
fn join(fixed: &[Widget], r: Widget, tall: bool) -> Option<Widget> {
    let (cols, rows) = grid(tall);
    let mut sizes: Vec<_> = (1..=cols)
        .flat_map(|w| (1..=rows).map(move |h| (w, h)))
        .filter(|&(w, h)| over(r, tall, [0, 0, w, h]).legal())
        .collect();
    sizes.sort_by(|a, b| strain(r, a.0, a.1).total_cmp(&strain(r, b.0, b.1)));
    let [least_w, least_h, ..] = over(r, tall, [0, 0, 1, 1]).bounds();
    // As far along and across as it is on the other grid.
    let [x, y, ..] = r.cells();
    let x = (x * cols as f32 / COLS as f32) as i32;
    let y = (y * rows as f32 / ROWS as f32) as i32;
    sizes
        .into_iter()
        .take(6)
        .chain([(least_w, least_h)])
        .find_map(|(w, h)| nearest_space(fixed, None, over(r, tall, [x, y, w, h])))
}

/// Puts the widgets of a screen on the tall grid or on the wide one. Those that were there
/// before go where they were.
pub fn turn_list(list: &mut Vec<Widget>, tall: bool) {
    if list.iter().all(|r| r.tall == tall) {
        return;
    }
    if list.iter().any(|r| r.stack.behind) {
        let mut front: Vec<_> = seen(list).copied().collect();
        turn_list(&mut front, tall);
        let places = list.iter_mut().filter(|r| !r.stack.behind);
        places.zip(front).for_each(|(r, next)| *r = next);
        settle(list);
        return agree(list);
    }
    let mut next: Vec<Option<Widget>> = vec![None; list.len()];
    let mut fixed: Vec<Widget> = list.iter().filter(|r| r.tall == tall).copied().collect();
    for (spot, &r) in next.iter_mut().zip(list.iter()) {
        if r.tall == tall {
            *spot = Some(r);
            continue;
        }
        let Some(at) = r.away else { continue };
        let mut item = over(r, tall, at);
        if !item.legal() {
            // It may have another face now.
            let [least_w, least_h, ..] = item.bounds();
            (item.w, item.h) = (item.w.max(least_w), item.h.max(least_h));
            item.constrain()
        }
        if lies(item, &fixed) {
            fixed.push(item);
            *spot = Some(item)
        }
    }
    if !fixed.is_empty() {
        for (spot, &r) in next.iter_mut().zip(list.iter()) {
            if spot.is_none()
                && let Some(item) = join(&fixed, r, tall)
            {
                fixed.push(item);
                *spot = Some(item)
            }
        }
        if let Some(all) = next.into_iter().collect() {
            *list = all;
            return;
        }
    }
    let mut order: Vec<_> = (0..list.len()).collect();
    order.sort_by_key(|&i| {
        let [x, y, ..] = list[i].cells().map(|n| (n * 4.) as i32);
        if tall { (x, y) } else { (y, x) }
    });
    let all = arrange(list, &order, tall).or_else(|| {
        // Equals next to each other take less room.
        order.sort_by_key(|&i| {
            let [w, h, ..] = over(list[i], tall, [0, 0, 1, 1]).bounds();
            (w, h)
        });
        arrange(list, &order, tall)
    });
    *list = all.unwrap_or_else(|| even(list, &order, tall))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sound(list: &[Widget], tall: bool) {
        for (i, r) in list.iter().enumerate() {
            let others: Vec<_> = list[..i].to_vec();
            assert!(r.tall == tall && lies(*r, &others), "{r:?} in {list:?}")
        }
    }

    fn gaming() -> Vec<Widget> {
        vec![
            rect(game::KIND, 0, 0, 14, 8),
            rect(voice::KIND, 14, 0, 16, 8),
            rect(kinds::MIXER, 30, 0, 18, 12),
            rect(timers::KIND, 0, 8, 14, 4),
            rect(kinds::COUNTER, 14, 8, 6, 4),
        ]
    }

    #[test]
    fn turning_back_restores_the_arrangement() {
        let wide = gaming();
        let mut list = wide.clone();
        turn_list(&mut list, true);
        sound(&list, true);
        assert!(list.iter().all(|r| r.legal()));
        // Most of the display is in use.
        assert!(
            list.iter().map(|r| r.w * r.h).sum::<i32>() > 440,
            "{list:?}"
        );
        // Moved on the tall grid, and still there after a while on the wide one.
        list.pop();
        let tall = list.clone();
        turn_list(&mut list, false);
        let places = |list: &[Widget]| list.iter().map(|r| r.cells()).collect::<Vec<_>>();
        assert_eq!(places(&list), places(&wide[..4]));
        turn_list(&mut list, true);
        assert_eq!(list, tall);
    }

    #[test]
    fn a_new_widget_leaves_the_others_where_they_were() {
        let wide = vec![
            rect(kinds::CLOCK_FACE, 0, 0, 16, 6),
            rect(kinds::WEATHER, 0, 6, 16, 6),
        ];
        let mut list = wide.clone();
        turn_list(&mut list, true);
        list.push(
            nearest_space(
                &list,
                None,
                over(rect(kinds::COUNTER, 0, 0, 6, 4), true, [0, 0, 6, 4]),
            )
            .unwrap(),
        );
        list[2].away = None;
        turn_list(&mut list, false);
        sound(&list, false);
        assert_eq!(list[0].cells(), wide[0].cells());
        assert_eq!(list[1].cells(), wide[1].cells());
        // One from the wide grid joins those on the tall one.
        turn_list(&mut list, true);
        let before = list.clone();
        list.push(rect(kinds::DICE, 20, 0, 4, 4));
        turn_list(&mut list, true);
        sound(&list, true);
        assert_eq!(list[..3], before[..]);
    }

    #[test]
    fn both_places_are_saved() {
        let mut lists = vec![gaming(), vec![]];
        let mut plain = Vec::new();
        encode(&lists, &mut plain);
        assert!(plain.starts_with(b"GRID5"));
        for list in &mut lists {
            turn_list(list, true)
        }
        let mut bytes = Vec::new();
        encode(&lists, &mut bytes);
        assert!(bytes.starts_with(b"GRID7"));
        let mut read = decode(&bytes).unwrap();
        assert!(read.iter().flatten().all(|r| !r.tall));
        for list in &mut read {
            turn_list(list, true)
        }
        assert_eq!(read, lists);
        assert!((0..bytes.len()).all(|n| decode(&bytes[..n]).is_none()));
    }

    #[test]
    fn any_screen_can_be_turned() {
        // Filled at random with whatever is allowed, down to the smallest sizes.
        let mut seed = 7u32;
        let mut next = move |n: i32| {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (seed >> 8) as i32 % n
        };
        for round in 0..120 {
            let start = round % 2 == 1;
            let (cols, rows) = grid(start);
            let mut list: Vec<Widget> = Vec::new();
            for _ in 0..90 {
                let mut r = over(rect(next(97) as usize, 0, 0, 0, 0), start, [0; 4]);
                r.away = None;
                let [w, h, max_w, max_h] = r.bounds();
                if round % 3 > 0 {
                    (r.w, r.h) = (w, h)
                } else {
                    (r.w, r.h) = (w + next(max_w - w + 1), h + next(max_h - h + 1))
                }
                r.constrain();
                (r.x, r.y) = (next(cols), next(rows));
                list.extend(nearest_space(&list, None, r));
            }
            let first = list.clone();
            turn_list(&mut list, !start);
            sound(&list, !start);
            let mut bytes = Vec::new();
            encode(&vec![list.clone()], &mut bytes);
            assert!(decode(&bytes).is_some(), "{list:?}");
            turn_list(&mut list, start);
            for (a, b) in list.iter().zip(&first) {
                assert_eq!(a.cells(), b.cells())
            }
        }
    }

    #[test]
    fn a_few_widgets_use_the_whole_height() {
        let mut list = vec![
            rect(kinds::CLOCK_FACE, 0, 0, 16, 6),
            rect(kinds::WEATHER, 0, 6, 16, 6),
        ];
        turn_list(&mut list, true);
        sound(&list, true);
        let [a, b] = list[..] else { panic!() };
        let (top, gap, low) = (a.y, b.y - a.y - a.h, LONG - b.y - b.h);
        assert!(top >= gap && low >= gap && (top - low).abs() <= 1 && low - gap <= 2);
        assert!(gap > 2, "{list:?}");
    }
}
