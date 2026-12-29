//! Devices find each other without a server. One asks the whole network at once, and also every address on its own,
//! because many phones don't hear the first kind while they sleep and some routers drop it. Whoever is ready to
//! receive answers with its name.

use std::io::{self, ErrorKind};
use std::net::{Ipv4Addr, SocketAddr, UdpSocket};
use std::time::{Duration, Instant};

use crate::tidy;

const ASK: &[u8; 5] = b"FDRP?";
const ANSWER: &[u8; 5] = b"FDRP!";
/// Ask again after this long, as either letter can get lost.
const AGAIN: Duration = Duration::from_millis(700);

/// How the question reached the device.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Way {
    Everyone,
    Direct,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Device {
    pub name: String,
    pub at: SocketAddr,
    /// Which question got through, and how long the first answer took.
    pub way: Way,
    pub took: Duration,
}

/// The question: the mark, how it was asked, and a number that the answer repeats.
fn ask(way: Way, number: u64) -> Vec<u8> {
    [&ASK[..], &[way as u8], &number.to_le_bytes()].concat()
}

/// The answer to a question, or nothing if it isn't one.
fn answer(question: &[u8], port: u16, name: &str) -> Option<Vec<u8>> {
    let rest = question.strip_prefix(ASK)?;
    (rest.len() == 9).then(|| [&ANSWER[..], rest, &port.to_le_bytes(), tidy(name).as_bytes()].concat())
}

/// How it was asked, the port for files and the name, if this answers the question with that number.
fn read_answer(letter: &[u8], number: u64) -> Option<(Way, u16, String)> {
    let (head, name) = letter.strip_prefix(ANSWER)?.split_at_checked(11)?;
    let way = if head[0] == Way::Everyone as u8 { Way::Everyone } else { Way::Direct };
    let same = head[1..9] == number.to_le_bytes();
    same.then(|| (way, u16::from_le_bytes([head[9], head[10]]), tidy(&String::from_utf8_lossy(name))))
}

/// Tells whoever asks that this device is ready. `port` is where it takes files. Only returns if the socket breaks.
pub fn be_found(socket: &UdpSocket, port: u16, name: &str) -> io::Error {
    let mut room = [0; 64];
    loop {
        match socket.recv_from(&mut room) {
            Ok((n, from)) => {
                if let Some(letter) = answer(&room[..n], port, name) {
                    // If it gets lost, they ask again.
                    let _ = socket.send_to(&letter, from);
                }
            }
            Err(e) if matches!(e.kind(), ErrorKind::Interrupted | ErrorKind::ConnectionRefused) => {}
            Err(e) => return e,
        }
    }
}

/// Everyone who is ready on this device's networks. Waits for all of `wait`, as another may still answer.
pub fn find(port: u16, wait: Duration) -> io::Result<Vec<Device>> {
    let homes = home_network::homes();
    let mut to = vec![(Ipv4Addr::BROADCAST, Way::Everyone)];
    to.extend(homes.iter().map(|h| (h.everyone(), Way::Everyone)));
    to.extend(homes.iter().filter(|h| !h.tailscale).flat_map(|h| h.others()).map(|ip| (ip, Way::Direct)));
    let own: Vec<Ipv4Addr> = homes.iter().map(|h| h.ip).collect();
    let mut found = find_among(&to, port, wait)?;
    found.retain(|d| !own.iter().any(|ip| d.at.ip() == *ip));
    Ok(found)
}

/// Asks these addresses, and says who answered, quickest first.
pub fn find_among(to: &[(Ipv4Addr, Way)], port: u16, wait: Duration) -> io::Result<Vec<Device>> {
    let socket = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0))?;
    socket.set_broadcast(true)?;
    // Different for each search, so that late answers to an earlier one don't count.
    let number = std::time::UNIX_EPOCH.elapsed().map_or(0, |t| t.as_nanos() as u64) ^ std::process::id() as u64;
    let start = Instant::now();
    let (mut next, mut asked) = (start, false);
    let mut found: Vec<Device> = Vec::new();
    let mut room = [0; 512];
    // Asking everyone can take a slow phone a while, and answers need their time after that.
    let mut end = start + wait;
    while Instant::now() < end {
        if Instant::now() >= next {
            next += AGAIN;
            for (ip, way) in to {
                // One network can be unreachable while another works.
                let _ = socket.send_to(&ask(*way, number), (*ip, port));
            }
            if !asked {
                (asked, end) = (true, Instant::now() + wait);
            }
        }
        let quiet = next.min(end).saturating_duration_since(Instant::now());
        socket.set_read_timeout(Some(quiet.max(Duration::from_millis(1))))?;
        let Ok((n, from)) = socket.recv_from(&mut room) else { continue };
        let Some((way, port, name)) = read_answer(&room[..n], number) else { continue };
        let at = SocketAddr::new(from.ip(), port);
        if !found.iter().any(|d| d.at == at) {
            found.push(Device { name, at, way, took: start.elapsed() });
        }
    }
    Ok(found)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_answer_repeats_the_question() {
        let question = ask(Way::Direct, 77);
        let letter = answer(&question, 4000, "Pixel").unwrap();
        assert_eq!(read_answer(&letter, 77), Some((Way::Direct, 4000, "Pixel".to_string())));
        let letter = answer(&ask(Way::Everyone, 5), 4000, "Pixel").unwrap();
        assert_eq!(read_answer(&letter, 5).unwrap().0, Way::Everyone);
        assert_eq!(read_answer(&letter, 6), None, "an answer to another search");
    }

    #[test]
    fn other_letters_are_ignored() {
        for odd in [&b""[..], b"FDRP?", b"FDRP?123456789x", b"HELLO123456789"] {
            assert_eq!(answer(odd, 1, "x"), None);
        }
        for odd in [&b""[..], b"FDRP!", b"FDRP!123456789", b"FDRP?12345678901"] {
            assert_eq!(read_answer(odd, 0), None);
        }
    }

    #[test]
    fn a_ready_device_is_found_and_a_silent_address_is_not() {
        let socket = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let port = socket.local_addr().unwrap().port();
        std::thread::spawn(move || be_found(&socket, 4321, "Pixel"));
        let to = [(Ipv4Addr::new(127, 0, 0, 9), Way::Direct), (Ipv4Addr::LOCALHOST, Way::Direct)];
        let start = Instant::now();
        // Long enough to ask twice, and it still counts once.
        let found = find_among(&to, port, Duration::from_millis(900)).unwrap();
        assert!(start.elapsed() >= Duration::from_millis(900) && start.elapsed() < Duration::from_secs(3));
        assert_eq!(found.len(), 1, "{found:?}");
        assert_eq!((found[0].name.as_str(), found[0].at), ("Pixel", (Ipv4Addr::LOCALHOST, 4321).into()));
        assert!(found[0].took < Duration::from_millis(600), "{found:?}");
    }

    /// The first question is lost here, so only asking again finds it.
    #[test]
    fn a_lost_question_is_asked_again() {
        let socket = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let port = socket.local_addr().unwrap().port();
        std::thread::spawn(move || {
            socket.recv_from(&mut [0; 64]).unwrap();
            be_found(&socket, 1, "Late")
        });
        let found = find_among(&[(Ipv4Addr::LOCALHOST, Way::Direct)], port, Duration::from_millis(1200)).unwrap();
        assert_eq!(found.len(), 1);
        assert!(found[0].took >= AGAIN);
    }

    /// Asking this many takes longer than the wait. All who answer must still be heard, not only the first.
    #[test]
    fn answers_get_their_time_after_a_slow_round() {
        let one = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let port = one.local_addr().unwrap().port();
        let two = UdpSocket::bind((Ipv4Addr::new(127, 0, 0, 2), port)).unwrap();
        for socket in [one, two] {
            std::thread::spawn(move || be_found(&socket, 1, "Patient"));
        }
        let mut to = vec![(Ipv4Addr::new(127, 0, 0, 9), Way::Direct); 60_000];
        to.extend([1, 2].map(|n| (Ipv4Addr::new(127, 0, 0, n), Way::Direct)));
        assert_eq!(find_among(&to, port, Duration::from_millis(30)).unwrap().len(), 2);
    }
}
