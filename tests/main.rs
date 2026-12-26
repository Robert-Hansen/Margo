//! Tests that need several crates at once. Tests of one crate live in that crate.
pub use margo_app::*;

use rune::{Cx, El};
use rune_kit::Kit;
use std::time::{Duration, Instant};
use testing::{reach, tap};

mod together {
    mod backup;
    mod calendar;
    mod charts_panel;
    mod clipboard;
    mod commands;
    mod connections;
    mod dashboard;
    mod devices;
    mod dice;
    mod extras;
    mod finder;
    mod flair;
    mod flair_swipe;
    mod folder;
    mod instruments;
    mod layout;
    mod links;
    mod literals;
    mod menu_tests;
    mod profiles;
    mod release;
    mod screens;
    mod sizes;
    mod spacing;
    mod speed;
    mod startup;
    mod support;
    mod tasks;
    #[cfg(windows)]
    mod tasks_reader_win;
    mod themes;
    mod themes_motion;
    mod thresholds;
    mod timers;
    mod unpack;
    mod upgrade;
    mod voice;
    mod window;
    mod words;
    mod work;
    mod ytm;
    mod ytm_discord;
    mod ytm_lines;
    mod ytm_sound;
}
