use super::*;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

#[derive(Clone, Default)]
pub struct Updates(pub Arc<Mutex<Frames>>);

#[derive(Default)]
pub struct Frames {
    pub values: HashMap<(u64, usize), (String, Option<Instant>)>,
    pub last: Option<Instant>,
}

impl Updates {
    pub fn active(&self) -> bool {
        self.0
            .lock()
            .unwrap()
            .last
            .is_some_and(|t| t.elapsed().as_millis() < 300)
    }
}
