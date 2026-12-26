pub const MAX_SENSORS: usize = 4;
pub const ALL_SENSORS: u8 = (1 << MAX_SENSORS) - 1;

// Keep slots stable across removal and undo. Legacy pairs stored mode zero.
pub fn sensor_mask(mode: u8) -> u8 {
    match mode & ALL_SENSORS {
        0 => 3,
        mask => mask,
    }
}
