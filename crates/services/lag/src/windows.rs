//! Asks with what Windows has for `ping`, which needs no rights.
use super::{
    Link,
    measure::{Echo, Net},
};
use std::{net::Ipv4Addr, ptr::NonNull, time::Instant};
use windows::Win32::{
    NetworkManagement::{
        IpHelper::{
            FreeMibTable, GetBestRoute2, GetIfEntry2, GetIpForwardTable2, GetIpInterfaceEntry,
            ICMP_ECHO_REPLY, IP_OPTION_INFORMATION, IcmpCloseHandle, IcmpCreateFile, IcmpSendEcho,
            MIB_IF_ROW2, MIB_IPFORWARD_ROW2, MIB_IPFORWARD_TABLE2, MIB_IPINTERFACE_ROW,
        },
        Ndis::IfOperStatusUp,
    },
    Networking::WinSock::{AF_INET, SOCKADDR_IN, SOCKADDR_INET},
};

/// Answers later than this are lost, in milliseconds.
const WAIT: u32 = 1000;
/// What `Status` holds: an answer, and one from somebody on the way.
const ANSWERED: u32 = 0;
const ON_THE_WAY: u32 = 11013;
/// Kinds of network cards.
const ETHERNET: u32 = 6;
const WIFI: u32 = 71;

/// Windows brings all that this needs.
pub fn ready() -> bool {
    true
}

/// Asks an address, or who is so many steps on the way to it.
pub fn ping(to: Ipv4Addr, steps: u8) -> Option<Echo> {
    let data = [0u8; 32];
    let options = IP_OPTION_INFORMATION {
        Ttl: steps,
        ..Default::default()
    };
    // One answer with the data and what Windows adds to it, on a border that fits all of it.
    let mut room = [0u64; 32];
    let size = size_of_val(&room) as u32;
    // SAFETY: the handle is closed again, and Windows writes no more than `size` into `room`.
    let (count, took) = unsafe {
        let handle = IcmpCreateFile().ok()?;
        let start = Instant::now();
        let count = IcmpSendEcho(
            handle,
            u32::from_ne_bytes(to.octets()),
            data.as_ptr().cast(),
            data.len() as u16,
            Some(&raw const options),
            room.as_mut_ptr().cast(),
            size,
            WAIT,
        );
        let took = start.elapsed();
        let _ = IcmpCloseHandle(handle);
        (count, took)
    };
    if count == 0 {
        return None;
    }
    // SAFETY: Windows wrote one answer to the start of `room`, which is large enough for it.
    let reply = unsafe { room.as_ptr().cast::<ICMP_ECHO_REPLY>().read() };
    matches!(reply.Status, ANSWERED | ON_THE_WAY).then(|| Echo {
        from: Ipv4Addr::from(reply.Address.to_ne_bytes()),
        took: took.as_secs_f32() * 1000.,
    })
}

fn address(a: &SOCKADDR_INET) -> Option<Ipv4Addr> {
    // SAFETY: only addresses of the old kind are asked for.
    let a = unsafe { a.Ipv4.sin_addr.S_un.S_addr };
    Some(Ipv4Addr::from(a.to_ne_bytes())).filter(|a| !a.is_unspecified())
}

/// What Windows knows about the network card of a route, if that is connected.
fn card(route: &MIB_IPFORWARD_ROW2) -> Option<MIB_IF_ROW2> {
    let mut card = MIB_IF_ROW2 {
        InterfaceLuid: route.InterfaceLuid,
        ..Default::default()
    };
    // SAFETY: it says which card it is about.
    let found = unsafe { GetIfEntry2(&raw mut card) };
    (found.is_ok() && card.OperStatus == IfOperStatusUp).then_some(card)
}

/// Whether it is a part one could touch, not one that a program made.
fn real(card: &MIB_IF_ROW2) -> bool {
    card.InterfaceAndOperStatusFlags._bitfield & 1 != 0
}

/// How much Windows avoids it.
fn cost(route: &MIB_IPFORWARD_ROW2) -> u32 {
    let mut row = MIB_IPINTERFACE_ROW {
        Family: AF_INET,
        InterfaceLuid: route.InterfaceLuid,
        ..Default::default()
    };
    // SAFETY: it says which card it is about.
    let found = unsafe { GetIpInterfaceEntry(&raw mut row) };
    route.Metric + if found.is_ok() { row.Metric } else { 0 }
}

/// All ways out of the house.
fn ways_out() -> Vec<MIB_IPFORWARD_ROW2> {
    let mut table: *mut MIB_IPFORWARD_TABLE2 = std::ptr::null_mut();
    // SAFETY: Windows makes the table, which has as many rows as it says, and frees it.
    unsafe {
        let done = GetIpForwardTable2(AF_INET, &raw mut table);
        let Some(table) = NonNull::new(table).filter(|_| done.is_ok()) else {
            return Vec::new();
        };
        let table = table.as_ptr();
        let rows = (&raw const (*table).Table).cast::<MIB_IPFORWARD_ROW2>();
        let all = std::slice::from_raw_parts(rows, (*table).NumEntries as usize);
        let out = all.iter().filter(|r| r.DestinationPrefix.PrefixLength == 0);
        let out = out.copied().collect();
        FreeMibTable(table.cast());
        out
    }
}

/// The way that Windows takes to an address.
fn taken(to: Ipv4Addr) -> Option<MIB_IPFORWARD_ROW2> {
    let mut place = SOCKADDR_IN {
        sin_family: AF_INET,
        ..Default::default()
    };
    place.sin_addr.S_un.S_addr = u32::from_ne_bytes(to.octets());
    let to = SOCKADDR_INET { Ipv4: place };
    let (mut route, mut from) = (MIB_IPFORWARD_ROW2::default(), SOCKADDR_INET::default());
    let (route_to, from_to) = (&raw mut route, &raw mut from);
    // SAFETY: all of them live until it returns.
    let found = unsafe { GetBestRoute2(None, 0, None, &raw const to, 0, route_to, from_to) };
    found.is_ok().then_some(route)
}

/// None without a network.
pub fn net(to: Ipv4Addr) -> Option<Net> {
    let taken = taken(to)?;
    let cards = ways_out().into_iter().filter_map(|r| Some((r, card(&r)?)));
    let home = cards.filter(|(_, c)| real(c)).min_by_key(|(r, _)| cost(r));
    // A network card shared with virtual computers hides behind one that Windows made.
    let shared = || {
        let card = card(&taken)?;
        matches!(card.Type, ETHERNET | WIFI).then_some((taken, card))
    };
    let home = home.or_else(shared);
    let next = |r: &MIB_IPFORWARD_ROW2| address(&r.NextHop);
    let used = home.is_some_and(|(r, _)| r.InterfaceIndex == taken.InterfaceIndex);
    let link = match home.map(|(_, card)| card.Type) {
        Some(WIFI) => Link::Wifi,
        Some(ETHERNET) => Link::Cable,
        _ => Link::Unknown,
    };
    Some(Net {
        link,
        router: home.and_then(|(r, _)| next(&r)),
        vpn: !used,
        tunnel: next(&taken).filter(|_| !used),
    })
}
