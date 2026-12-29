//! The addresses that this computer has in its networks. A VPN pretends to be a network too, and takes everything that
//! has no better way to go. So asking the system for "the" way out finds the VPN, and not the home network behind it.

use std::net::Ipv4Addr;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Home {
    pub ip: Ipv4Addr,
    mask: u32,
    /// The adapter of Tailscale, which joins someone's devices wherever they are. It looks like any other VPN, but the
    /// others can be reached through it.
    pub tailscale: bool,
}

/// Goes by the name of the adapter, as other VPNs can have the same kind of address.
fn is_tailscale(name: &str) -> bool {
    name.to_lowercase().contains("tailscale")
}

impl Home {
    /// Reaches everyone in that network, and goes there even while a VPN takes the rest.
    pub fn everyone(&self) -> Ipv4Addr {
        (u32::from(self.ip) | !self.mask).into()
    }

    /// Every address that someone else in that network can have. A large network has none here: asking thousands of
    /// addresses one by one takes too long.
    pub fn others(&self) -> impl Iterator<Item = Ipv4Addr> + use<> {
        let (own, first) = (u32::from(self.ip), u32::from(self.ip) & self.mask);
        let last = if self.mask.leading_ones() >= 23 { first | !self.mask } else { first };
        (first.saturating_add(1)..last).filter(move |ip| *ip != own).map(Ipv4Addr::from)
    }

    /// One of these leads out of it, so there is a router. Virtual machines have networks without one.
    fn has_router(&self, routers: &[Ipv4Addr]) -> bool {
        let net = |ip: Ipv4Addr| u32::from(ip) & self.mask;
        !self.alone() && routers.iter().any(|r| net(*r) == net(self.ip))
    }

    /// Nobody else is in it. This is how most VPNs look.
    fn alone(&self) -> bool {
        self.mask.leading_ones() >= 31
    }
}

/// The networks that others can be in, likely home networks first.
pub fn homes() -> Vec<Home> {
    choose(system::all(), &system::routers())
}

fn choose(mut all: Vec<Home>, routers: &[Ipv4Addr]) -> Vec<Home> {
    all.retain(|h| !(h.ip.is_loopback() || h.ip.is_unspecified() || h.ip.is_link_local()));
    let useful = |h: &Home| h.tailscale || !h.alone();
    if all.iter().any(useful) {
        all.retain(useful);
    }
    // Routers at home mostly give out 192.168, while VPNs and virtual machines prefer the others.
    all.sort_by_key(|h| {
        let kind = match h.ip.octets() {
            [192, 168, ..] => 0,
            _ if h.ip.is_private() => 1,
            _ => 2,
        };
        (h.tailscale, !h.has_router(routers), kind)
    });
    all.dedup();
    all
}

#[cfg(unix)]
mod system {
    use super::Home;
    use std::net::Ipv4Addr;

    /// Where traffic for everywhere else is sent.
    pub fn routers() -> Vec<Ipv4Addr> {
        std::fs::read_to_string("/proc/net/route").map_or(Vec::new(), |t| routers_in(&t))
    }

    /// One route a line: adapter, destination, router, flags, three numbers and the mask, with addresses in network order.
    pub fn routers_in(text: &str) -> Vec<Ipv4Addr> {
        let one = |line: &str| {
            let words: Vec<&str> = line.split_whitespace().collect();
            let hex = |n: usize| u32::from_str_radix(words.get(n)?, 16).ok();
            (hex(1)? == 0 && hex(7)? == 0 && hex(2)? != 0).then_some(Ipv4Addr::from(u32::from_be(hex(2)?)))
        };
        text.lines().skip(1).filter_map(one).collect()
    }

    pub fn all() -> Vec<Home> {
        let mut out = Vec::new();
        let mut list: *mut libc::ifaddrs = std::ptr::null_mut();
        // Safety: the system fills a list that stays until it is freed below. Addresses may be missing, and are only
        // read as IPv4 where they say so.
        unsafe {
            if libc::getifaddrs(&mut list) != 0 {
                return out;
            }
            let read = |a: *const libc::sockaddr| {
                let v4 = !a.is_null() && (*a).sa_family as i32 == libc::AF_INET;
                v4.then(|| u32::from_be(std::ptr::read_unaligned(a.cast::<libc::sockaddr_in>()).sin_addr.s_addr))
            };
            let mut at = list;
            while !at.is_null() {
                let a = &*at;
                if let (true, Some(ip), Some(mask)) =
                    (a.ifa_flags & libc::IFF_UP as u32 != 0, read(a.ifa_addr), read(a.ifa_netmask))
                {
                    let name = std::ffi::CStr::from_ptr(a.ifa_name).to_string_lossy();
                    out.push(Home { ip: ip.into(), mask, tailscale: super::is_tailscale(&name) });
                }
                at = a.ifa_next;
            }
            libc::freeifaddrs(list);
        }
        out
    }
}

#[cfg(windows)]
mod system {
    use super::Home;
    use std::net::Ipv4Addr;

    /// MIB_IPADDRROW. Addresses are in network order.
    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    struct Row {
        addr: u32,
        index: u32,
        mask: u32,
        broadcast: u32,
        reassembly: u32,
        unused: u16,
        kind: u16,
    }

    const ROOM: usize = 64;
    const DISCONNECTED: u16 = 8;

    /// MIB_IPADDRTABLE with room for that many.
    #[repr(C)]
    struct Table {
        count: u32,
        rows: [Row; ROOM],
    }

    #[link(name = "iphlpapi")]
    extern "system" {
        fn GetIpAddrTable(table: *mut Table, size: *mut u32, sorted: i32) -> u32;
        fn GetIpForwardTable(table: *mut u32, size: *mut u32, sorted: i32) -> u32;
        fn ConvertInterfaceIndexToLuid(index: u32, luid: *mut u64) -> u32;
        fn ConvertInterfaceLuidToAlias(luid: *const u64, name: *mut u16, room: usize) -> u32;
    }

    /// What the adapter is called in Windows' settings.
    fn name(index: u32) -> String {
        let (mut luid, mut name) = (0, [0; 257]);
        // Safety: the system writes one number, and then no more letters than there is room for. Both answer 0 if they did.
        let known = unsafe {
            ConvertInterfaceIndexToLuid(index, &mut luid) == 0
                && ConvertInterfaceLuidToAlias(&luid, name.as_mut_ptr(), name.len()) == 0
        };
        let len = name.iter().position(|c| *c == 0).filter(|_| known).unwrap_or(0);
        String::from_utf16_lossy(&name[..len])
    }

    /// Where traffic for everywhere else is sent.
    pub fn routers() -> Vec<Ipv4Addr> {
        // The count, and then a MIB_IPFORWARDROW of 14 numbers for each route: destination, mask, policy, router...
        const ROW: usize = 14;
        let mut table: Vec<u32> = vec![0; 1 + ROW * 64];
        for _ in 0..3 {
            let mut size = (table.len() * 4) as u32;
            // Safety: the size is that of the table, and the system writes no more than that. It answers 0 if it did,
            // and else says how much room it needs.
            if unsafe { GetIpForwardTable(table.as_mut_ptr(), &mut size, 0) } == 0 {
                let rows = table[1..].chunks_exact(ROW).take(table[0] as usize);
                return rows
                    .filter(|r| r[0] == 0 && r[1] == 0 && r[3] != 0)
                    .map(|r| u32::from_be(r[3]).into())
                    .collect();
            }
            table.resize((size as usize / 4 + 1 + ROW * 8).max(table.len()), 0);
        }
        Vec::new()
    }

    pub fn all() -> Vec<Home> {
        let mut table = Table { count: 0, rows: [Row::default(); ROOM] };
        let mut size = std::mem::size_of::<Table>() as u32;
        // Safety: the size is that of the table, and the system writes no more than that. It answers 0 if it did.
        if unsafe { GetIpAddrTable(&mut table, &mut size, 0) } != 0 {
            return Vec::new();
        }
        let rows = table.rows.iter().take(table.count as usize).filter(|r| r.kind & DISCONNECTED == 0);
        rows.map(|r| Home {
            ip: u32::from_be(r.addr).into(),
            mask: u32::from_be(r.mask),
            tailscale: super::is_tailscale(&name(r.index)),
        })
        .collect()
    }

    /// Without names, Tailscale couldn't be told from other VPNs.
    #[test]
    fn adapters_have_names() {
        let known: Vec<String> = (1..64).map(name).filter(|n| !n.is_empty()).collect();
        eprintln!("{known:?}");
        assert!(!known.is_empty());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn home(ip: [u8; 4], bits: u32) -> Home {
        Home { ip: ip.into(), mask: u32::MAX << (32 - bits), tailscale: false }
    }

    #[test]
    fn a_vpn_does_not_hide_the_home_network() {
        let (vpn, wifi) = (home([10, 67, 12, 5], 32), home([192, 168, 1, 20], 24));
        assert_eq!(choose(vec![vpn, home([127, 0, 0, 1], 8), home([169, 254, 3, 4], 16), wifi], &[]), [wifi]);
        // Another kind of VPN, that looks like a network.
        let other = home([10, 8, 0, 2], 24);
        assert_eq!(choose(vec![other, wifi], &[]), [wifi, other]);
        // Better than nothing.
        assert_eq!(choose(vec![vpn], &[]), [vpn]);
    }

    #[test]
    fn the_network_with_a_router_comes_first() {
        let (machine, wifi) = (home([192, 168, 16, 1], 20), home([172, 16, 1, 215], 24));
        let routers = [Ipv4Addr::new(10, 64, 0, 1), Ipv4Addr::new(172, 16, 1, 1)];
        assert_eq!(choose(vec![machine, wifi], &routers), [wifi, machine]);
    }

    #[test]
    fn tailscale_is_shown_and_other_vpns_are_not() {
        let tailscale = Home { tailscale: true, ..home([100, 101, 2, 3], 32) };
        let (mullvad, wifi) = (home([100, 70, 0, 9], 32), home([172, 16, 1, 215], 24));
        assert_eq!(choose(vec![tailscale, mullvad, wifi], &[]), [wifi, tailscale]);
        assert_eq!(choose(vec![mullvad, tailscale], &[]), [tailscale]);
        assert!(is_tailscale("tailscale0") && is_tailscale("Tailscale") && !is_tailscale("wg0-mullvad"));
    }

    #[cfg(target_endian = "little")]
    #[cfg(unix)]
    #[test]
    fn routers_are_read() {
        let text = "Iface\tDestination\tGateway\tFlags\tRefCnt\tUse\tMetric\tMask\tMTU\tWindow\tIRTT\n\
            wlan0\t00000000\t010110AC\t0003\t0\t0\t600\t00000000\t0\t0\t0\n\
            vpn0\t00000000\t00000000\t0001\t0\t0\t0\t00000000\t0\t0\t0\n\
            wlan0\t000110AC\t00000000\t0001\t0\t0\t600\t00FFFFFF\t0\t0\t0\n";
        assert_eq!(system::routers_in(text), [Ipv4Addr::new(172, 16, 1, 1)]);
    }

    #[test]
    fn everyone_in_a_network_can_be_reached() {
        assert_eq!(home([192, 168, 1, 20], 24).everyone(), Ipv4Addr::new(192, 168, 1, 255));
        assert_eq!(home([10, 0, 5, 20], 22).everyone(), Ipv4Addr::new(10, 0, 7, 255));
    }

    #[test]
    fn everyone_else_can_be_asked_one_by_one() {
        let small: Vec<_> = home([192, 168, 1, 2], 29).others().collect();
        assert_eq!(small, [1, 3, 4, 5, 6].map(|n| Ipv4Addr::new(192, 168, 1, n)));
        assert_eq!(home([192, 168, 1, 20], 24).others().count(), 253);
        assert_eq!(home([10, 0, 4, 20], 23).others().count(), 509);
        assert_eq!(home([10, 0, 5, 20], 22).others().count(), 0);
        assert_eq!(home([10, 0, 5, 20], 32).others().count(), 0);
    }

    /// What the system says fits what it uses itself, with the bytes in the right order.
    #[test]
    fn the_system_knows_its_addresses() {
        let all = system::all();
        eprintln!("{all:?} {:?}", system::routers());
        assert!(all.iter().any(|h| h.ip == Ipv4Addr::LOCALHOST && h.mask == 0xff00_0000), "{all:?}");
        for h in homes() {
            assert!(std::net::UdpSocket::bind((h.ip, 0)).is_ok(), "{h:?}");
        }
    }
}
