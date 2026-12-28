//! Draws a whole screen and lets the user arrange it.
pub mod agents;
pub mod appearance;
pub mod backup;
pub mod battery;
pub mod calendar;
pub mod charts;
pub mod clipboard;
pub mod coin;
pub mod commands;
pub mod connections;
pub mod dashboard;
pub mod day;
pub mod devices;
pub mod dice;
pub mod extras;
pub mod faces;
pub mod folder;
pub mod game;
pub mod guide;
pub mod house;
pub mod instruments;
pub mod lag;
pub mod layout;
pub mod library;
pub mod links;
pub mod lookup;
pub mod messages;
mod months;
pub mod music;
pub mod own;
pub mod pack;
pub mod playback;
pub mod power;
pub mod prefs;
pub mod race;
pub mod rain;
pub mod scenes;
pub mod screens;
pub mod setup;
pub mod strip;
pub mod tasks;
pub mod themes;
pub mod thresholds;
pub mod tile;
pub mod timers;
pub mod twitch;
pub mod unifi;
pub mod voice;
pub mod work;
pub mod ytm;

pub use margo_ui_counters::*;
pub use tile::*;

use controls::Feedback;
use controls::SelectField;
use controls::body;
use controls::group;
use controls::muted;
use controls::setting;
use input::media;
use rune::{Color, El, TextStyle, Tx, col, el, oklcha, row, text};
use rune_kit::{ButtonVariant, Kit};
use std::{
    fs,
    time::{Duration, Instant},
};
use sysinfo::System;
