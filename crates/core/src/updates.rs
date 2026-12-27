use super::*;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

#[derive(Clone, Default)]
pub struct Updates(pub Arc<Mutex<Frames>>);

#[derive(Default)]
pub struct Frames {
    pub values: HashMap<(u64, usize), (String, Option<Instant>)>,
}
