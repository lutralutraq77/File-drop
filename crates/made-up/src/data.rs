//! The made-up devices, files and folders, and the situations to try.

use contract::{Device, File, Got, Kind, On};

/// What the made-up world does.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Situation {
    Home,
    Tailscale,
    Vpn,
    Looking,
    Nobody,
    Offline,
    Silent,
    Breaks,
    Full,
}

impl Situation {
    pub const ALL: [(Situation, &str); 9] = [
        (Situation::Home, "At home"),
        (Situation::Tailscale, "On Tailscale"),
        (Situation::Vpn, "On another VPN"),
        (Situation::Looking, "Still looking for devices"),
        (Situation::Nobody, "No device found"),
        (Situation::Offline, "No network"),
        (Situation::Silent, "Nobody answers"),
        (Situation::Breaks, "The connection breaks"),
        (Situation::Full, "The receiver is full"),
    ];
}

pub fn devices(on: On, now: Situation) -> Vec<Device> {
    let device = |id: &str, name: &str, kind| Device { id: id.into(), name: name.into(), kind };
    let mut found = vec![
        match on {
            On::Computer => device("phone", "Pocket phone", Kind::Phone),
            On::Phone => device("pc", "Desk computer", Kind::Computer),
        },
        device("laptop", "Old laptop", Kind::Laptop),
    ];
    match now {
        Situation::Vpn | Situation::Looking | Situation::Nobody | Situation::Offline => return vec![],
        Situation::Tailscale => {}
        _ => found.push(device("tablet", "Guest tablet", Kind::Tablet)),
    }
    found
}

fn file(name: &str, kilobytes: u64, hue: Option<u16>) -> File {
    File { name: name.into(), bytes: kilobytes * 1000, hue }
}

pub fn files(on: On) -> Vec<File> {
    match on {
        On::Computer => vec![
            file("Holiday plan.pdf", 1300, None),
            file("Mountain hut.jpg", 6400, Some(150)),
            file("Notes from the walk.txt", 100, None),
            file("Recipe cards.pdf", 2200, None),
            file("Sailing clip.mp4", 142_000, Some(200)),
            file("Tax letter, scanned.pdf", 900, None),
            file("Window view.jpg", 3600, Some(320)),
        ],
        On::Phone => vec![
            file("Lake at dusk.jpg", 4200, Some(20)),
            file("Bread, first try.jpg", 3100, Some(38)),
            file("Tram stop.jpg", 2800, Some(215)),
            file("Garden in May.jpg", 5000, Some(110)),
            file("Red door.jpg", 2400, Some(355)),
            file("Night market.jpg", 3900, Some(275)),
            file("Harbour walk.mp4", 86_000, Some(190)),
            file("Repair receipt.pdf", 400, None),
            file("Packing list.txt", 100, None),
        ],
    }
}

/// What the other device sends.
pub fn incoming(on: On) -> Vec<File> {
    match on {
        On::Computer => {
            files(On::Phone).into_iter().filter(|f| ["Lake at dusk.jpg", "Tram stop.jpg"].contains(&&*f.name)).collect()
        }
        On::Phone => files(On::Computer).into_iter().take(1).collect(),
    }
}

pub fn received(on: On) -> Vec<Got> {
    let file = match on {
        On::Computer => file("Window view.jpg", 3600, Some(320)),
        On::Phone => file("Bus timetable.pdf", 600, None),
    };
    vec![Got { file, from: "Old laptop".into() }]
}

/// Folders to save in. The first one is Downloads.
pub fn folders(on: On) -> Vec<String> {
    let all: &[&str] = match on {
        On::Computer => &[
            "~/Downloads",
            "~",
            "~/Documents",
            "~/Documents/Taxes",
            "~/Pictures",
            "~/Pictures/Holidays",
            "/media/usb-stick",
        ],
        On::Phone => &["Downloads", "Documents", "Documents/Trips", "Pictures", "Pictures/Family"],
    };
    all.iter().map(|f| f.to_string()).collect()
}
