//! The task manager, spread over eight widgets: what is open, how it is doing and what it uses.
pub mod reader;

pub use reader::PAST;

use super::*;

/// All open apps in a list.
pub const LIST: usize = kinds::OPEN_APPS;
/// The list next to one app.
pub const DETAILS: usize = kinds::APP_DETAILS;
/// Who uses what.
pub const SHARE: usize = kinds::SHARES;
pub const BLOCKS: usize = kinds::MEMORY_BLOCKS;
pub const BUSIEST: usize = kinds::BUSIEST;
pub const ONE: usize = kinds::ONE_APP;
pub const HELP: usize = kinds::STUCK;
pub const ICONS: usize = kinds::APP_ICONS;
/// One for each app, so that it looks the same in every widget.
pub const COLORS: [u32; 10] = [
    0xFF8F6B, 0xF2C14E, 0x56B4E9, 0xA9B2FF, 0x2F7FB8, 0xD5DCE8, 0x5CC9A7, 0xE58AC0, 0x9A7BE0,
    0xB9C75A,
];
