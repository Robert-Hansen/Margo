//! Measures the way to a server, and says where it is slow: at home, at the provider or there.
//! It asks the router, the provider and the server for a small answer every two seconds, as
//! `ping` does.
mod judge;
mod kept;
mod measure;
mod state;
#[cfg(unix)]
mod unix;
#[cfg(windows)]
mod windows;

pub use judge::{Bad, Part, Verdict};
pub use kept::{Kept, host};
pub use state::{HOUR, MINUTES, Point, Shared, State, watch};

/// The three that are asked: the router, the provider or VPN, and the server.
pub const STOPS: usize = 3;
pub const ROUTER: usize = 0;
pub const MIDDLE: usize = 1;
pub const SERVER: usize = 2;

/// How the computer reaches the router.
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub enum Link {
    Cable,
    Wifi,
    #[default]
    Unknown,
}

/// What is known about the way.
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub struct Way {
    /// None without a network.
    pub link: Option<Link>,
    pub vpn: bool,
    /// Who can be asked at all.
    pub asked: [bool; STOPS],
}

/// How long each took to answer, in milliseconds. None did not answer.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Round {
    /// In seconds since 1970.
    pub at: i64,
    pub took: [Option<f32>; STOPS],
}
