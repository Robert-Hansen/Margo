//! Asks with the `ping` of the system, as asking directly needs rights on many of them.
use super::{
    Link,
    measure::{Echo, Net},
};
use margo_platform::telemetry;
use std::{net::Ipv4Addr, time::Instant};

/// Asks an address, or who is so many steps on the way to it.
pub fn ping(to: Ipv4Addr, steps: u8) -> Option<Echo> {
    let (steps, to) = (steps.to_string(), to.to_string());
    // Both wait for a second.
    let args = if cfg!(target_os = "macos") {
        ["-n", "-c", "1", "-W", "1000", "-m", &steps, &to]
    } else {
        ["-n", "-c", "1", "-W", "1", "-t", &steps, &to]
    };
    let mut command = telemetry::command("ping").ok()?;
    let start = Instant::now();
    // It fails when somebody on the way answers, which is still an answer.
    let out = command.env("LC_ALL", "C").args(args).output().ok()?;
    let took = start.elapsed().as_secs_f32() * 1000.;
    answer(&String::from_utf8_lossy(&out.stdout), took)
}

/// Who answered. `took` counts when the answer does not say how long it took.
fn answer(text: &str, took: f32) -> Option<Echo> {
    let fits = |l: &&str| l.contains(" time=") || l.contains("Time to live exceeded");
    let line = text.lines().find(fits)?;
    let after = |word: &str| line.split_once(word).map(|(_, rest)| rest);
    let from = after("From ").or_else(|| after("from "))?;
    let from = from.split([' ', ':']).next()?.parse().ok()?;
    let said = after(" time=").and_then(|rest| rest.split_whitespace().next()?.parse().ok());
    Some(Echo {
        from,
        took: said.unwrap_or(took),
    })
}

/// The word behind another one.
fn behind<'a>(text: &'a str, word: &str) -> Option<&'a str> {
    let mut words = text.split_whitespace();
    words.find(|w| *w == word)?;
    words.next()
}

/// A way out of the house: the router and the network card.
type Out = (Option<Ipv4Addr>, String);

fn net_of(taken: Out, home: Option<Out>, link: Link) -> Net {
    let used = home.as_ref().is_some_and(|(_, card)| *card == taken.1);
    Net {
        link,
        router: home.and_then(|(router, _)| router),
        vpn: !used,
        tunnel: taken.0.filter(|_| !used),
    }
}

/// None without a network.
#[cfg(not(target_os = "macos"))]
pub fn net(to: Ipv4Addr) -> Option<Net> {
    let taken = telemetry::run("ip", &["-4", "-o", "route", "get", &to.to_string()])?;
    let taken = (
        behind(&taken, "via").and_then(|a| a.parse().ok()),
        behind(&taken, "dev")?.to_owned(),
    );
    let card = |name: &str| std::path::Path::new("/sys/class/net").join(name);
    let table = std::fs::read_to_string("/proc/net/route").unwrap_or_default();
    let home = ways_out(&table).into_iter().find(|(_, name)| {
        // What a program made has no device.
        card(name).join("device").exists()
    });
    let link = match &home {
        Some((_, name)) if card(name).join("wireless").exists() => Link::Wifi,
        Some(_) => Link::Cable,
        None => Link::Unknown,
    };
    Some(net_of(taken, home, link))
}

/// The ways out in `/proc/net/route`, the one that is used first at the front.
#[cfg(not(target_os = "macos"))]
fn ways_out(table: &str) -> Vec<Out> {
    let one = |line: &str| {
        let words: Vec<&str> = line.split_whitespace().collect();
        let [name, "00000000", router, _, _, _, cost, "00000000", ..] = words[..] else {
            return None;
        };
        let router = u32::from_str_radix(router, 16).ok()?;
        let router = Ipv4Addr::from(router.to_ne_bytes());
        let router = Some(router).filter(|a| !a.is_unspecified());
        Some((cost.parse::<u32>().ok()?, (router, name.to_owned())))
    };
    let mut all: Vec<_> = table.lines().filter_map(one).collect();
    all.sort_by_key(|(cost, _)| *cost);
    all.into_iter().map(|(_, out)| out).collect()
}

/// None without a network.
#[cfg(target_os = "macos")]
pub fn net(to: Ipv4Addr) -> Option<Net> {
    let taken = telemetry::run("route", &["-n", "get", &to.to_string()])?;
    let taken = (
        behind(&taken, "gateway:").and_then(|a| a.parse().ok()),
        behind(&taken, "interface:")?.to_owned(),
    );
    let table = telemetry::run("netstat", &["-rn", "-f", "inet"]).unwrap_or_default();
    // The system does not tell simply whether a card has a cable.
    Some(net_of(taken, way_out(&table), Link::Unknown))
}

/// The first way out through a real network card.
#[cfg(target_os = "macos")]
fn way_out(table: &str) -> Option<Out> {
    table.lines().find_map(|line| {
        let words: Vec<&str> = line.split_whitespace().collect();
        let ["default", router, _, name, ..] = words[..] else {
            return None;
        };
        let real = name.starts_with("en");
        real.then(|| (router.parse().ok(), name.to_owned()))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn answers_of_both_kinds() {
        let good = "PING 1.1.1.1 (1.1.1.1) 56(84) bytes of data.\n\
            64 bytes from 1.1.1.1: icmp_seq=1 ttl=57 time=9.12 ms\n";
        let from = |a: [u8; 4], took| {
            Some(Echo {
                from: a.into(),
                took,
            })
        };
        assert_eq!(answer(good, 20.), from([1, 1, 1, 1], 9.12));
        let linux = "From 100.64.0.1 icmp_seq=1 Time to live exceeded\n";
        assert_eq!(answer(linux, 20.), from([100, 64, 0, 1], 20.));
        let mac = "92 bytes from 100.64.0.1: Time to live exceeded\n";
        assert_eq!(answer(mac, 20.), from([100, 64, 0, 1], 20.));
        let none = "From 192.168.1.5 icmp_seq=1 Destination Host Unreachable\n";
        assert_eq!(answer(none, 20.), None);
        assert_eq!(answer("", 20.), None);
    }

    #[test]
    fn a_vpn_hides_the_provider() {
        let router = Some(Ipv4Addr::new(192, 168, 1, 1));
        let card = |name: &str| (router, name.to_owned());
        let plain = net_of(card("en0"), Some(card("en0")), Link::Wifi);
        assert!(!plain.vpn && plain.tunnel.is_none() && plain.router == router);
        let hidden = net_of((None, "utun4".into()), Some(card("en0")), Link::Wifi);
        assert!(hidden.vpn && hidden.tunnel.is_none() && hidden.router == router);
    }

    #[test]
    #[cfg(not(target_os = "macos"))]
    fn the_table_of_linux() {
        let table = "Iface\tDestination\tGateway\tFlags\tRefCnt\tUse\tMetric\tMask\n\
            wlan0\t00000000\t0101A8C0\t0003\t0\t0\t600\t00000000\t0\t0\t0\n\
            eth0\t00000000\t0100000A\t0003\t0\t0\t100\t00000000\t0\t0\t0\n\
            eth0\t0000000A\t00000000\t0001\t0\t0\t100\t000000FF\t0\t0\t0\n";
        let one = |a: [u8; 4], name: &str| (Some(a.into()), name.to_owned());
        let all = [one([10, 0, 0, 1], "eth0"), one([192, 168, 1, 1], "wlan0")];
        assert_eq!(ways_out(table), all);
        let line = "1.1.1.1 via 10.0.0.1 dev eth0 src 10.0.0.7 uid 1000";
        assert_eq!(behind(line, "via"), Some("10.0.0.1"));
        assert_eq!(behind(line, "dev"), Some("eth0"));
    }

    #[test]
    #[cfg(target_os = "macos")]
    fn the_table_of_a_mac() {
        let table = "Destination  Gateway  Flags  Netif Expire\n\
            default  link#20  UCSg  utun4\n\
            default  192.168.1.1  UGScg  en0\n";
        let found = (Some([192, 168, 1, 1].into()), "en0".to_owned());
        assert_eq!(way_out(table), Some(found));
    }
}
