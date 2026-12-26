//! What the water tracker counts. Its mode holds the goal, the daily reset and the drink.
use super::*;

pub const WATER: u8 = 0;
pub const SODA: u8 = 1;
pub const WINE: u8 = 2;

/// Three goals, with and without the daily reset, for each drink.
pub const MODES: u8 = 18;

pub fn mode(goal: u8, daily: bool, drink: u8) -> u8 {
    goal + 3 * u8::from(daily) + 6 * drink
}

/// Which of the three goals it is.
pub fn goal(mode: u8) -> u8 {
    mode % 3
}

pub fn is_daily(mode: u8) -> bool {
    mode / 3 % 2 == 1
}

pub fn drink(mode: u8) -> u8 {
    mode / 6
}

/// How many glasses the goals are. Nobody should aim for ten glasses of wine.
pub fn goals(mode: u8) -> [u8; 3] {
    if drink(mode) == WATER {
        [6, 8, 10]
    } else {
        [2, 4, 6]
    }
}

/// Water has the accent of the theme. The others look like themselves.
pub fn color(s: &Deck, mode: u8) -> Color {
    match drink(mode) {
        SODA => Color::srgb(0x9A4E1C),
        WINE => Color::srgb(0xB3193F),
        _ => tint(s),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_mode_keeps_all_three_choices() {
        for n in 0..MODES {
            assert_eq!(mode(goal(n), is_daily(n), drink(n)), n);
            assert!(drink(n) <= WINE);
        }
        // Saved before there were other drinks.
        assert_eq!((goal(4), is_daily(4), drink(4)), (1, true, WATER));
    }
}
