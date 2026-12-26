//! The first start: choose a display and a screen to begin with. The ready-made
//! layouts are also offered on every empty screen.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Step {
    Display,
    Widgets,
}
