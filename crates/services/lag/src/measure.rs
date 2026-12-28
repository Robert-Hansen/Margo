//! Finds the way to the server, and asks everybody on it once.
use super::{Link, MIDDLE, ROUTER, Round, SERVER, STOPS, Way};
use std::net::{Ipv4Addr, SocketAddr, ToSocketAddrs};

#[cfg(unix)]
use super::unix as system;
#[cfg(windows)]
use super::windows as system;

pub use system::ready;

/// The internet as a whole: Cloudflare, which is close to nearly everybody.
const INTERNET: Ipv4Addr = Ipv4Addr::new(1, 1, 1, 1);
/// Far enough for any server.
const FAR: u8 = 64;
/// The provider is one of the first few behind the router.
const NEAR: std::ops::RangeInclusive<u8> = 2..=5;

/// How the computer is connected, as the system knows it.
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub struct Net {
    pub link: Link,
    pub router: Option<Ipv4Addr>,
    pub vpn: bool,
    /// The other end of the VPN.
    pub tunnel: Option<Ipv4Addr>,
}

/// An answer: from whom, and after how many milliseconds.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Echo {
    pub from: Ipv4Addr,
    pub took: f32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Middle {
    Host(Ipv4Addr),
    /// So many steps towards the server. Many providers only answer when asked like that.
    Step(u8),
}

/// Everything that is needed to ask.
#[derive(Clone, PartialEq, Debug)]
pub struct Path {
    /// What was typed.
    name: String,
    net: Option<Net>,
    server: Option<Ipv4Addr>,
    middle: Option<Middle>,
}

/// Whether somebody at home has this address. Providers use 100.64.0.0/10 themselves.
fn at_home(a: Ipv4Addr) -> bool {
    a.is_private() || a.is_link_local() || a.is_loopback()
}

fn resolve(name: &str) -> Option<Ipv4Addr> {
    if name.is_empty() {
        return Some(INTERNET);
    }
    let mut all = (name, 0).to_socket_addrs().ok()?;
    all.find_map(|a| match a {
        SocketAddr::V4(a) => Some(*a.ip()),
        SocketAddr::V6(_) => None,
    })
}

/// Which step towards the server the provider is. `before` is tried first.
fn provider(to: Ipv4Addr, before: Option<Middle>) -> Option<Middle> {
    let there = |step: &u8| {
        let echo = system::ping(to, *step);
        echo.is_some_and(|echo| !at_home(echo.from) && echo.from != to)
    };
    let known = match before {
        Some(Middle::Step(step)) => Some(step),
        _ => None,
    };
    let step = known.into_iter().chain(NEAR).find(there);
    step.map(Middle::Step)
}

impl Path {
    /// Finds it anew. What is still right in the one before stays.
    pub fn find(name: &str, before: Option<&Self>) -> Self {
        let before = before.filter(|p| p.name == name);
        // Without a connection no name is found, but the one from before still counts.
        let server = resolve(name).or_else(|| before?.server);
        let to = server.unwrap_or(INTERNET);
        let net = system::net(to);
        let middle = net.and_then(|net| {
            if net.vpn {
                net.tunnel.map(Middle::Host)
            } else {
                let before = before.filter(|p| p.net == Some(net) && p.server == server);
                let before = before.and_then(|p| p.middle);
                // While nothing comes through, the one from before is still the one to ask.
                provider(to, before).or(before)
            }
        });
        Self {
            name: name.into(),
            net,
            server,
            middle,
        }
    }

    pub fn way(&self) -> Way {
        let net = self.net.unwrap_or_default();
        let mut asked = [false; STOPS];
        asked[ROUTER] = net.router.is_some();
        asked[MIDDLE] = self.middle.is_some();
        asked[SERVER] = self.server.is_some();
        Way {
            link: self.net.map(|net| net.link),
            vpn: net.vpn,
            asked,
        }
    }

    /// Whether answers on the one still count for the other.
    pub fn like(&self, other: &Self) -> bool {
        self.name == other.name && self.net == other.net && self.server == other.server
    }

    /// Asks all of them at the same time.
    pub fn ask(&self, at: i64) -> Round {
        let took = |to: Ipv4Addr, steps: u8| {
            let echo = system::ping(to, steps)?;
            // Somebody else only says that it cannot be reached.
            (steps < FAR || echo.from == to).then_some(echo.took)
        };
        let router = self.net.and_then(|net| net.router);
        let middle = self.middle.map(|middle| match middle {
            Middle::Host(host) => (host, FAR),
            Middle::Step(step) => (self.server.unwrap_or(INTERNET), step),
        });
        let took = std::thread::scope(|s| {
            let router = s.spawn(|| took(router?, FAR));
            let middle = s.spawn(|| middle.and_then(|(to, steps)| took(to, steps)));
            let server = self.server.and_then(|to| took(to, FAR));
            let [router, middle] = [router, middle].map(|t| t.join().ok().flatten());
            [router, middle, server]
        });
        Round { at, took }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn homes_and_providers_have_other_addresses() {
        for home in ["192.168.1.1", "10.0.0.1", "172.16.4.1", "169.254.1.1"] {
            assert!(at_home(home.parse().unwrap()), "{home}");
        }
        for away in ["100.64.0.1", "1.1.1.1", "172.32.0.1"] {
            assert!(!at_home(away.parse().unwrap()), "{away}");
        }
    }

    #[test]
    #[ignore = "Asks the router, the provider and Cloudflare"]
    fn the_real_way_answers() {
        let path = Path::find("", None);
        let round = path.ask(0);
        println!("{:?} {:?}", path.way(), round.took);
        assert!(round.took[SERVER].is_some());
        assert!(path.like(&Path::find("", Some(&path))));
        let nobody = Path::find("no-such-name.invalid", None);
        assert!(!nobody.way().asked[SERVER]);
    }
}
