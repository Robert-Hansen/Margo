pub use margo_ui_tasks::layout::touch::*;

use super::*;

pub fn active(s: &Deck) -> bool {
    s.edit.touch.is_some()
}

fn finish(s: &mut Deck) {
    let Some(draft) = s.edit.touch.take() else {
        return;
    };
    s.edit.moving = None;
    s.edit.ghost = None;
    let page = s.page;
    let profile = s.profile;
    let name = s.names[page];
    let next = s.layouts[page].clone();
    if next == draft.base {
        return;
    }
    let selected = s.edit.selected.min(next.len().saturating_sub(1));
    if let Some(controller) = &s.controller {
        controller.update(move |d, _| {
            if !d.active
                || d.access.viewer
                || d.profile != profile
                || d.page != page
                || d.names.get(page) != Some(&name)
                || !d
                    .layouts
                    .get(page)
                    .is_some_and(|list| same(list, &draft.base))
                || d.edit.busy()
                || d.sidebar.dragging()
            {
                if d.active {
                    sync(d)
                }
                return;
            }
            commit(d, next, selected);
        })
    } else {
        s.layouts[page] = draft.base;
        commit(s, next, selected)
    }
}

pub fn stage(s: &mut Deck, list: Vec<Widget>, i: usize) {
    let Some(draft) = s.edit.touch.as_mut() else {
        return;
    };
    let old = std::mem::replace(&mut s.layouts[s.page], list);
    draft.undo.push(old);
    s.edit.selected = i.min(s.layouts[s.page].len().saturating_sub(1));
    s.edit.moving = None;
    s.edit.ghost = None;
    s.edit.limit = "";
}

pub fn hold(area: El, s: &Deck, i: usize, w: f32, h: f32) -> El {
    if s.access.viewer
        || s.folder.open.is_some()
        || s.edit
            .touch
            .as_ref()
            .is_some_and(|t| !t.holding || s.edit.selected != i)
    {
        return area;
    }
    // A long-press target participates in hit testing, so give its empty
    // surface the same swipe behavior as the canvas underneath.
    let stacked = s.layouts[s.page].get(i).is_some_and(|r| r.stacked());
    let area = if active(s) {
        area
    } else if stacked {
        stack::swipe(area, i, unit(w, h))
    } else {
        swipe_gesture(area, unit(w, h), |_| {})
    };
    area.on_long_press_drag(move |s: &mut Deck, d, tx| {
        if s.access.viewer || s.folder.open.is_some() {
            return;
        }
        if d.phase == rune::Phase::Down {
            if i >= s.layouts[s.page].len() {
                return;
            }
            s.edit.touch = Some(Draft {
                base: s.layouts[s.page].clone(),
                undo: Vec::new(),
                holding: true,
                pick: None,
            });
            s.swipe.position(s.page, 0., None);
            s.adjusting = None;
            s.edit.bounds = [0., 0., w, h];
        }
        if !active(s) {
            return;
        }
        tx.animated();
        drag(s, d, i, 0);
        if d.phase == rune::Phase::Up
            && let Some(t) = &mut s.edit.touch
        {
            t.holding = false
        }
    })
    .long_press_delay(Duration::from_millis(480))
}

fn handle(node: El, i: usize, corner: i32) -> El {
    node.on_drag(move |s: &mut Deck, d, tx| {
        if !active(s) {
            return;
        }
        tx.animated();
        drag(s, d, i, corner);
    })
    .touch_drags_at_once()
}

pub fn cover(s: &Deck, i: usize, item: Widget, w: f32, h: f32) -> El {
    let selected = s.edit.selected == i;
    // Big enough for a finger on a small display.
    let hit = 92_f32.min(w * 0.46).min(h * 0.49);
    let dot = hit * 0.72;
    let mut surface = handle(
        el().absolute(0., 0.)
            .size(w, h)
            .radius(15.)
            .border(
                if selected { 3. } else { 1.5 },
                if selected {
                    blue()
                } else {
                    ink(1.).alpha(0.44)
                },
            )
            .fill(blue().alpha(if selected { 0.09 } else { 0.03 }))
            .key(format!("touch-move-{i}"))
            .label(t!("editor-move", widget = name(item.kind)))
            .cursor(rune::Cursor::Grab),
        i,
        0,
    );
    if !selected {
        return surface;
    }
    for (corner, x, y) in [(1, w - hit, h - hit), (2, 0., 0.)] {
        surface = surface.child(handle(
            el().absolute(x, y)
                .size(hit, hit)
                .center()
                .key(format!("touch-resize-{i}-{corner}"))
                .label(t!("editor-resize", widget = name(item.kind)))
                .cursor(rune::Cursor::ResizeNwse)
                .child(
                    el().size(dot, dot)
                        .center()
                        .radius(dot * 0.35)
                        .fill(blue())
                        .border(1.5, ink(0.96))
                        .child(label(
                            if corner == 1 { "↘" } else { "↖" },
                            dot * 0.62,
                            themes::over(blue()),
                        )),
                ),
            i,
            corner,
        ))
    }
    surface
}

/// Starts without a finger on a widget.
pub fn begin(s: &mut Deck) {
    if s.access.viewer {
        return;
    }
    s.edit.touch = Some(Draft {
        base: s.layouts[s.page].clone(),
        undo: Vec::new(),
        holding: false,
        pick: None,
    });
    s.edit.selected = 0;
    s.swipe.position(s.page, 0., None);
    s.adjusting = None;
}

/// Where the smaller screen lies, and the buttons beside or below it.
fn areas(w: f32, h: f32) -> ([f32; 4], [f32; 4]) {
    if w > h * 1.6 {
        let part = if w > h * 2.4 { 0.784 } else { 0.72 };
        let (a, b) = (w * part, h * part);
        let pad = w * 0.014;
        let left = a + 2.6 * pad;
        let tools = [left, h * 0.055, w - left - pad, h * 0.89];
        ([pad, (h - b) / 2., a, b], tools)
    } else {
        let (a, b) = (w * 0.76, h * 0.76);
        let top = b + h * 0.035;
        let tools = [w * 0.05, top, w * 0.9, h - top - h * 0.015];
        ([(w - a) / 2., h * 0.015, a, b], tools)
    }
}

/// The open screen while it is changed on the display.
pub fn view(s: &Deck, w: f32, h: f32) -> El {
    let Some(draft) = &s.edit.touch else {
        return el();
    };
    let root = el().size(w, h);
    if draft.holding {
        // The widget stays under the finger that woke it.
        return root.child(dashboard::draw(s, w, h, false));
    }
    if let Some(pick) = draft.pick {
        return root.child(themes::outside(|| pick::view(s, pick, w, h)));
    }
    let ([x, y, a, b], tools) = areas(w, h);
    root.fill(ink(0.17))
        .child(
            el().key("touch-screen")
                .absolute(x, y)
                .size(a, b)
                .clip_rounded(b * 0.04)
                .on_layout(|s: &mut Deck, b| s.edit.bounds = b)
                .child(dashboard::draw(s, a, b, false)),
        )
        .child(themes::outside(|| buttons(s, draft, tools)))
}

struct Tool {
    key: &'static str,
    name: &'static str,
    /// Empty for none.
    glyph: &'static str,
    fill: Color,
    on: bool,
    act: fn(&mut Deck),
}

impl Tool {
    fn draw(self, w: f32, h: f32, u: f32) -> El {
        let words = if self.key == "touch-done" {
            themes::over(self.fill)
        } else {
            ink(1.)
        };
        let glyph = !self.glyph.is_empty();
        let room = w - if glyph { 44. } else { 16. } * u;
        let button = row()
            .size(w, h)
            .center()
            .gap(8. * u)
            .radius(16. * u)
            .fill(self.fill)
            .key(self.key)
            .role("button")
            .label(self.name)
            .children(glyph.then(|| icons::symbol(self.glyph, 19. * u, words)))
            .child(fitted(self.name, 15. * u, room, words));
        if !self.on {
            return button.opacity(0.45).inert();
        }
        button
            .focusable(true)
            .cursor(rune::Cursor::Pointer)
            .hover(ink(0.6).alpha(0.2))
            .press(ink(0.7).alpha(0.32))
            .feedback()
            .on_press(self.act)
    }
}

fn remove_selected(s: &mut Deck) {
    let mut list = s.layouts[s.page].clone();
    let i = s.edit.selected;
    if i < list.len() {
        list = take(&list, i);
        stage(s, list, i)
    }
}

fn step_back(s: &mut Deck) {
    if let Some(old) = s.edit.touch.as_mut().and_then(|d| d.undo.pop()) {
        s.edit.selected = s.edit.selected.min(old.len().saturating_sub(1));
        s.layouts[s.page] = old
    }
}

fn open(s: &mut Deck, instead: Option<usize>, beside: Option<usize>) {
    if let Some(draft) = &mut s.edit.touch {
        draft.pick = Some(Pick {
            instead,
            beside,
            group: library::OFTEN,
        })
    }
}

fn tools(selected: bool, changed: bool) -> [Tool; 7] {
    let tool = |key, name, glyph, on, act| Tool {
        key,
        name,
        glyph,
        fill: ink(0.3),
        on,
        act,
    };
    let swap = |s: &mut Deck| open(s, Some(s.edit.selected), None);
    let share = |s: &mut Deck| open(s, None, Some(s.edit.selected));
    let add = |s: &mut Deck| open(s, None, None);
    [
        tool("touch-swap", t!("editor-swap"), "swap", selected, swap),
        Tool {
            fill: oklcha(0.37, 0.09, 28., 1.),
            ..tool(
                "touch-remove",
                t!("common-remove"),
                "trash",
                selected,
                remove_selected,
            )
        },
        tool("touch-stack", t!("stacks-share"), "copy", selected, share),
        tool("touch-undo", t!("common-undo"), "undo", changed, step_back),
        tool("touch-add", t!("editor-add-widget"), "plus", true, add),
        tool("touch-cancel", t!("common-cancel"), "", true, cancel),
        Tool {
            fill: blue(),
            ..tool("touch-done", t!("common-done"), "", true, finish)
        },
    ]
}

fn buttons(s: &Deck, draft: &Draft, [x, y, w, h]: [f32; 4]) -> El {
    // Beside the screen there are four rows, below it two.
    let beside = w < h * 1.6;
    let (u, high, n) = if beside {
        ((w / 222.).min(h / 320.), 56., 2.)
    } else {
        ((w / 520.).min(h / 176.), 60., 4.)
    };
    let selected = s.layouts[s.page].get(s.edit.selected);
    // While a finger moves something, this tells its size or why it does not go there.
    let title = if !s.edit.limit.is_empty() {
        s.edit.limit.to_owned()
    } else if let Some((r, _)) = s.edit.ghost {
        format!("{} × {}", r.w, r.h)
    } else {
        selected
            .map_or(t!("editor-nothing-selected"), |r| name(r.kind))
            .to_owned()
    };
    let gap = 8. * u;
    let part = (w - gap * (n - 1.)) / n;
    let third = (w - gap * 2.) / 3.;
    let widths = if beside {
        [part, part, part, part, w, part, part]
    } else {
        [part, part, part, part, third, third, third]
    };
    let all = tools(selected.is_some(), !draft.undo.is_empty());
    let mut all = all
        .into_iter()
        .zip(widths)
        .map(|(tool, w)| tool.draw(w, high * u, u));
    let rows: &[usize] = if beside { &[2, 2, 1, 2] } else { &[4, 3] };
    let mut list = col()
        .key("touch-toolbar")
        .absolute(x, y)
        .size(w, h)
        .justify_between()
        .child(fitted(&title, 17. * u, w, ink(1.)));
    for &count in rows {
        let mut line = row().gap(gap);
        for tool in all.by_ref().take(count) {
            line = line.child(tool)
        }
        list = list.child(line)
    }
    list
}

pub fn scene(s: &mut Deck) {
    faces_scene(s);
    begin(s);
    s.edit.selected = 1
}

/// The list of widgets on the display, for pictures.
pub fn pick_scene(s: &mut Deck, instead: Option<usize>) {
    scene(s);
    open(s, instead, None)
}

#[cfg(test)]
mod tests;
