use super::*;

/// The memory of the computer, in bytes.
pub struct Memory {
    pub used: u64,
    pub free: u64,
    pub total: u64,
}

/// Made up in the pictures for the documentation.
pub fn memory(s: &Deck) -> Memory {
    if shows::on() {
        let total = 32 << 30;
        let used = (total as f64 * f64::from(shows::memory()) / 100.) as u64;
        return Memory {
            used,
            free: total - used,
            total,
        };
    }
    Memory {
        used: s.sys.used_memory(),
        free: s.sys.available_memory(),
        total: s.sys.total_memory(),
    }
}

pub fn reading(s: &Deck, id: usize) -> Option<f32> {
    match id {
        0 => s.data.gpu[0],
        1 => s.data.gpu[1],
        2 => {
            let m = memory(s);
            Some(100. * m.used as f32 / m.total.max(1) as f32)
        }
        _ => Some(s.history[23]),
    }
}

#[cfg(any(test, feature = "testing"))]
pub fn sensor_label(s: &Deck, id: usize, title: &str) -> String {
    let unit = if id == 0 { "°C" } else { "%" };
    let value = reading(s, id).map_or_else(
        || t!("common-unavailable").into(),
        |v| format!("{v:.0}{unit}"),
    );
    format!("{title}    {value}")
}
