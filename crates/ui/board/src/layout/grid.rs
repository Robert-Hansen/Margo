//! Where a widget may lie, and what makes room for it.
use super::*;

// [minimum columns, minimum rows, maximum columns, maximum rows].
// One grid unit on the EDGE is 53.33 x 60 physical pixels.
pub fn limits(kind: usize, tall: bool) -> [i32; 4] {
    blank(kind, 0, 0, tall).bounds()
}

/// A widget that is not on the display yet.
pub fn blank(kind: usize, w: i32, h: i32, tall: bool) -> Widget {
    Widget {
        tall,
        ..rect(kind, 0, 0, w, h)
    }
}

pub fn in_slot(widget: Widget, slot: Widget) -> Widget {
    Widget {
        x: slot.x,
        y: slot.y,
        w: slot.w,
        h: slot.h,
        ..widget
    }
}

// Recompute from the committed grid, so backing up the pointer undoes every shift.
pub fn placement(
    list: &[Widget],
    index: usize,
    dest: Widget,
    x: f32,
    y: f32,
) -> Option<Vec<Widget>> {
    let (cols, rows) = grid(dest.tall);
    if !(0.0..cols as f32).contains(&x) || !(0.0..rows as f32).contains(&y) {
        return None;
    }
    let mut next = list.to_vec();
    next[index] = dest;
    if dest.fits(list, Some(index)) {
        return Some(next);
    }
    // Preserve the existing swap gesture when both widgets fit each other's slots.
    if let Some((j, &other)) = list.iter().enumerate().find(|(j, b)| {
        *j != index
            && dest.overlaps(**b)
            && x >= b.x as f32
            && x < (b.x + b.w) as f32
            && y >= b.y as f32
            && y < (b.y + b.h) as f32
    }) {
        let a = in_slot(dest, other);
        let b = in_slot(other, list[index]);
        if a.legal() && b.legal() {
            next[index] = a;
            next[j] = b;
            return Some(next);
        }
    }
    reflow(list, index, dest, next)
}

pub fn candidates(
    kind: usize,
    x: f32,
    y: f32,
    grab: [f32; 2],
    tall: bool,
) -> impl Iterator<Item = Widget> {
    let (cols, rows) = grid(tall);
    let [least_w, least_h, ..] = limits(kind, tall);
    [
        (cols.min(16), if kind == kinds::MIXER { 12 } else { 6 }),
        (12, if kind == kinds::MIXER { 9 } else { 6 }),
        (12, if kind == kinds::MIXER { 5 } else { 6 }),
        (if tall { 6 } else { 8 }, 4),
        (least_w, least_h),
    ]
    .into_iter()
    .filter_map(move |(width, height)| {
        let mut r = blank(kind, width, height, tall);
        if kinds::is_sensors(kind) {
            r.mode = 1;
            r.w = height;
        }
        if kind == kinds::MIXER && height < 9 {
            r.mode = 1
        }
        r.constrain();
        let (width, height) = (r.w, r.h);
        r.x = ((x - width as f32 * grab[0]).round() as i32).clamp(0, cols - width);
        r.y = ((y - height as f32 * grab[1]).round() as i32).clamp(0, rows - height);
        r.legal().then_some(r)
    })
}

pub fn insert(s: &mut Deck, d: &mut rune::Drag, k: usize) {
    s.edit.landing = None;
    let up = matches!(d.phase, rune::Phase::Up);
    if d.cancelled || d.escaped {
        s.edit.moving = None;
        s.edit.ghost = None;
        return;
    }
    d.data = d.data.max(d.dx.hypot(d.dy));
    if d.data < 5. {
        if up {
            press(s, k)
        }
        return;
    }
    let list = &s.layouts[s.page];
    let (x, y) = local(s, d);
    let [left, top, w, h] = s.edit.bounds;
    let inside = (left - 7.0..left + w + 7.).contains(&d.window[0])
        && (top - 7.0..top + h + 7.).contains(&d.window[1]);
    let grab = [
        (d.start_x / d.w.max(1.)).clamp(0., 1.),
        (d.start_y / d.h.max(1.)).clamp(0., 1.),
    ];
    let proposed = if inside {
        library_plan(list, k, x, y, grab, s.tall)
    } else {
        None
    };
    if up {
        s.edit.moving = None;
        s.edit.ghost = None;
        let mut to = [
            d.window[0] - d.dx - d.start_x,
            d.window[1] - d.dy - d.start_y,
            d.w,
            d.h,
        ];
        let valid = proposed.is_some();
        if let Some(next) = proposed {
            let [x, y, width, height] = next.last().unwrap().pixels(w, h);
            let gap = widget_gap(s, s.page, w.max(h));
            to = [
                left + x + gap,
                top + y + gap,
                width - gap * 2.,
                height - gap * 2.,
            ];
            let last = next.len() - 1;
            commit(s, next, last);
            // Whoever searched may want another one of what was found.
            let search = std::mem::take(&mut s.search);
            prefs::close(s);
            s.search = search
        } else if inside {
            s.status = notices::check(t!("editor-make-space"))
        }
        let from = [
            d.window[0] - grab[0] * to[2],
            d.window[1] - grab[1] * to[3],
            to[2],
            to[3],
        ];
        s.edit.landing = Some(Landing {
            start: Instant::now(),
            kind: k,
            from,
            to,
            valid,
        });
        return;
    }
    s.status.clear();
    s.edit.ghost = proposed.as_ref().and_then(|v| v.last().map(|&r| (r, true)));
    s.edit.moving = Some(MovePreview {
        index: list.len(),
        source: DragSource::Library {
            kind: k,
            pointer: d.window,
            grab,
            size: [d.w, d.h],
        },
        proposed,
    });
}

pub fn destination(s: &Deck, i: usize, id: usize) -> Option<Vec<Widget>> {
    let list = &s.layouts[s.page];
    let mut r = *list.get(i)?;
    let (cols, rows) = grid(s.tall);
    let x = id as i32 % cols;
    let y = id as i32 / cols;
    if (r.x, r.y) == (x, y) || x + r.w > cols || y + r.h > rows {
        return None;
    }
    r.x = x;
    r.y = y;
    placement(list, i, r, x as f32, y as f32).filter(|next| agreed(list, next))
}

pub fn positions(s: &Deck, i: usize) -> Vec<(usize, String)> {
    let (cols, rows) = grid(s.tall);
    (0..cols * rows)
        .filter(|id| destination(s, i, *id as usize).is_some())
        .map(|id| {
            (
                id as usize,
                t!("editor-cell", row = id / cols + 1, column = id % cols + 1),
            )
        })
        .collect()
}

/// The free cells of a screen, counted so that any size is checked at once.
pub struct Room {
    cols: i32,
    rows: i32,
    /// How many cells are taken above and to the left of each corner.
    taken: Vec<i32>,
}

impl Room {
    pub fn of(list: &[Widget], tall: bool) -> Self {
        let (cols, rows) = grid(tall);
        let mut taken = vec![0; ((cols + 1) * (rows + 1)) as usize];
        let at = |x: i32, y: i32| (y * (cols + 1) + x) as usize;
        for y in 0..rows {
            for x in 0..cols {
                let here =
                    |r: &Widget| (r.x..r.x + r.w).contains(&x) && (r.y..r.y + r.h).contains(&y);
                taken[at(x + 1, y + 1)] = taken[at(x, y + 1)] + taken[at(x + 1, y)]
                    - taken[at(x, y)]
                    + i32::from(list.iter().any(here))
            }
        }
        Self { cols, rows, taken }
    }

    fn free(&self, [x, y, w, h]: [i32; 4]) -> bool {
        let at = |x: i32, y: i32| self.taken[(y * (self.cols + 1) + x) as usize];
        at(x + w, y + h) - at(x, y + h) - at(x + w, y) + at(x, y) == 0
    }

    /// Whether the widget fits somewhere at its smallest size.
    pub fn takes(&self, kind: usize, tall: bool) -> bool {
        let r = sizes(kind, tall)[0];
        (0..=self.rows - r.h).any(|y| (0..=self.cols - r.w).any(|x| self.free([x, y, r.w, r.h])))
    }

    pub fn takes_any(&self, tall: bool) -> bool {
        library::catalog().any(|kind| self.takes(kind, tall))
    }

    /// The largest free part.
    pub fn largest(&self) -> Option<[i32; 4]> {
        let mut best = None;
        let mut most = 0;
        for y in 0..self.rows {
            for x in 0..self.cols {
                let mut w = self.cols - x;
                for h in 1..=self.rows - y {
                    while w > 0 && !self.free([x, y, w, h]) {
                        w -= 1
                    }
                    if w * h > most {
                        most = w * h;
                        best = Some([x, y, w, h])
                    }
                }
            }
        }
        best
    }
}

pub fn first_space(list: &[Widget], kind: usize, tall: bool) -> Option<Widget> {
    let (cols, rows) = grid(tall);
    (0..rows)
        .flat_map(|b| (0..cols).map(move |a| (a, b)))
        .filter_map(|(a, b)| vacant(list, kind, a as f32, b as f32, tall))
        .max_by_key(|r| r.w * r.h)
}

/// The widgets with the one that `find` gives. On a tall display the others move together if
/// it does not fit between them.
pub fn joined(list: &[Widget], find: impl Fn(&[Widget]) -> Option<Widget>) -> Option<Vec<Widget>> {
    if let Some(r) = find(list) {
        return Some([list, &[r]].concat());
    }
    let mut next = list.to_vec();
    let mut order: Vec<_> = (0..list.len()).filter(|&i| list[i].tall).collect();
    order.sort_by_key(|&i| list[i].y);
    for i in order {
        while next[i].y > 0 {
            let y = next[i].y - 1;
            let up = Widget { y, ..next[i] };
            let mut others = next.iter().enumerate().filter(|(j, _)| *j != i);
            if others.any(|(_, b)| up.overlaps(*b)) {
                break;
            }
            next[i] = up
        }
    }
    let r = find(&next)?;
    next.push(r);
    Some(next)
}
