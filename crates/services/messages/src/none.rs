//! Systems where Margo cannot read the notifications of other programs.
use super::*;

pub fn read(_: &HashSet<u32>) -> Result<(HashSet<u32>, Vec<Message>), Reach> {
    Err(Reach::Missing)
}

pub fn remove(_: u32) {}
