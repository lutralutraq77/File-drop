//! One file over one connection. The sender says who it is and what it has, the receiver says yes or no, and only then
//! the file goes across. A checksum at the end shows that it arrived whole.

use std::fs::File;
use std::io::{self, BufReader, ErrorKind, Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use crate::{place, tidy};

const MARK: &[u8; 5] = b"FDRP1";
/// How long someone has to tap Accept, and how long a connection may be silent otherwise.
pub const TO_ANSWER: Duration = Duration::from_secs(60);
const SILENT: Duration = Duration::from_secs(15);
const PIECE: usize = 128 * 1024;
const YES: u8 = 1;
const NO: u8 = 0;

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Offer {
    pub from: String,
    pub file: String,
    pub size: u64,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Received {
    Saved(PathBuf),
    Declined,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Sent {
    Arrived,
    Declined,
}

/// FNV-1a. It finds accidents, not someone who changes the file on purpose.
struct Sum(u64);

impl Sum {
    fn new() -> Sum {
        Sum(0xcbf2_9ce4_8422_2325)
    }

    fn add(&mut self, bytes: &[u8]) {
        for b in bytes {
            self.0 = (self.0 ^ *b as u64).wrapping_mul(0x0100_0000_01b3);
        }
    }
}

fn wrong(why: &str) -> io::Error {
    io::Error::new(ErrorKind::InvalidData, why)
}

fn write_text(out: &mut Vec<u8>, text: &str) {
    out.extend((text.len() as u16).to_le_bytes());
    out.extend(text.as_bytes());
}

fn read_text(from: &mut impl Read) -> io::Result<String> {
    let mut long = [0; 2];
    from.read_exact(&mut long)?;
    let long = u16::from_le_bytes(long) as usize;
    if long > 1024 {
        return Err(wrong("the name is too long"));
    }
    let mut text = vec![0; long];
    from.read_exact(&mut text)?;
    Ok(String::from_utf8_lossy(&text).into_owned())
}

fn read_number(from: &mut impl Read) -> io::Result<u64> {
    let mut number = [0; 8];
    from.read_exact(&mut number)?;
    Ok(u64::from_le_bytes(number))
}

fn read_offer(from: &mut impl Read) -> io::Result<Offer> {
    let mut mark = [0; 5];
    from.read_exact(&mut mark)?;
    if mark != *MARK {
        return Err(wrong("this isn't File-drop, or another version of it"));
    }
    let (who, file) = (read_text(from)?, read_text(from)?);
    Ok(Offer { from: tidy(&who), file: place::safe_name(&file), size: read_number(from)? })
}

/// Moves exactly `size` bytes, and gives their checksum. `progress` hears how many there have been.
fn copy(from: &mut impl Read, to: &mut impl Write, size: u64, progress: &mut dyn FnMut(u64)) -> io::Result<u64> {
    let mut room = vec![0; PIECE];
    let (mut done, mut sum) = (0, Sum::new());
    while done < size {
        let most = (size - done).min(PIECE as u64) as usize;
        let n = match from.read(&mut room[..most]) {
            Ok(0) => return Err(io::Error::new(ErrorKind::UnexpectedEof, "it stopped before the end of the file")),
            Ok(n) => n,
            Err(e) if e.kind() == ErrorKind::Interrupted => continue,
            Err(e) => return Err(e),
        };
        to.write_all(&room[..n])?;
        sum.add(&room[..n]);
        done += n as u64;
        progress(done);
    }
    Ok(sum.0)
}

/// Sends one file, once the other side has said yes.
pub fn send(to: SocketAddr, from: &str, path: &Path, progress: &mut dyn FnMut(u64)) -> io::Result<Sent> {
    let file = File::open(path)?;
    let about = file.metadata()?;
    if !about.is_file() {
        return Err(wrong("only a file can be sent, not a folder"));
    }
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    let mut line = TcpStream::connect_timeout(&to, SILENT)?;
    line.set_write_timeout(Some(SILENT))?;
    line.set_read_timeout(Some(TO_ANSWER + SILENT))?;
    let mut offer = MARK.to_vec();
    write_text(&mut offer, &tidy(from));
    write_text(&mut offer, &name);
    offer.extend(about.len().to_le_bytes());
    line.write_all(&offer)?;
    if !said_yes(&mut line)? {
        return Ok(Sent::Declined);
    }
    let sum = copy(&mut BufReader::new(file), &mut line, about.len(), progress)?;
    line.write_all(&sum.to_le_bytes())?;
    if said_yes(&mut line)? { Ok(Sent::Arrived) } else { Err(wrong("the file was damaged on the way")) }
}

fn said_yes(line: &mut TcpStream) -> io::Result<bool> {
    let mut answer = [0];
    line.read_exact(&mut answer)?;
    Ok(answer[0] == YES)
}

/// Takes one file into `folder`, if `accept` says yes. Until it is whole, its name ends in ".part".
pub fn receive(
    mut line: TcpStream,
    folder: &Path,
    accept: &mut dyn FnMut(&Offer) -> bool,
    progress: &mut dyn FnMut(&Offer, u64),
) -> io::Result<(Offer, Received)> {
    line.set_read_timeout(Some(SILENT))?;
    line.set_write_timeout(Some(SILENT))?;
    let offer = read_offer(&mut line)?;
    let asked = Instant::now();
    if !accept(&offer) || asked.elapsed() > TO_ANSWER {
        line.write_all(&[NO])?;
        return Ok((offer, Received::Declined));
    }
    let (part, mut file) = place::new_file(folder, &format!("{}.part", offer.file))?;
    let saved = (|| {
        line.write_all(&[YES])?;
        let sum = copy(&mut line, &mut file, offer.size, &mut |done| progress(&offer, done))?;
        if read_number(&mut line)? != sum {
            line.write_all(&[NO])?;
            return Err(wrong("the file was damaged on the way"));
        }
        // Holds the final name first, so that nothing else can take it before the move.
        let (path, _) = place::new_file(folder, &offer.file)?;
        std::fs::rename(&part, &path)?;
        Ok(path)
    })();
    match saved {
        Ok(path) => {
            line.write_all(&[YES])?;
            Ok((offer, Received::Saved(path)))
        }
        Err(e) => {
            let _ = std::fs::remove_file(&part);
            Err(e)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::place::test_folder;
    use std::net::{Ipv4Addr, TcpListener};
    use std::thread;

    /// A receiver that takes one connection and answers `yes`.
    fn receiver(folder: &Path, yes: bool) -> (SocketAddr, thread::JoinHandle<io::Result<(Offer, Received)>>) {
        let door = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let (at, folder) = (door.local_addr().unwrap(), folder.to_path_buf());
        (at, thread::spawn(move || receive(door.accept()?.0, &folder, &mut |_| yes, &mut |_, _| ())))
    }

    fn files(folder: &Path) -> Vec<String> {
        let mut all: Vec<_> =
            std::fs::read_dir(folder).unwrap().map(|f| f.unwrap().file_name().into_string().unwrap()).collect();
        all.sort();
        all
    }

    #[test]
    fn the_checksum_is_the_known_one() {
        let sum = |text: &[u8]| {
            let mut s = Sum::new();
            s.add(text);
            s.0
        };
        // From the FNV authors' own list.
        assert_eq!((sum(b""), sum(b"a"), sum(b"foobar")), (0xcbf29ce484222325, 0xaf63dc4c8601ec8c, 0x85944171f73967e8));
    }

    #[test]
    fn a_file_arrives_whole() {
        let (here, there) = (test_folder("out"), test_folder("in"));
        // Longer than two pieces, and not a round number.
        let data: Vec<u8> = (0..300_007u32).map(|n| (n * 7 / 3) as u8).collect();
        for (name, data) in [("big.bin", &data[..]), ("empty.txt", &[])] {
            std::fs::write(here.join(name), data).unwrap();
            let (at, other) = receiver(&there, true);
            let mut last = 0;
            assert_eq!(send(at, "Laptop", &here.join(name), &mut |n| last = n).unwrap(), Sent::Arrived);
            let (offer, got) = other.join().unwrap().unwrap();
            assert_eq!(offer, Offer { from: "Laptop".into(), file: name.into(), size: data.len() as u64 });
            assert_eq!(got, Received::Saved(there.join(name)));
            assert_eq!(std::fs::read(there.join(name)).unwrap(), data);
            assert_eq!(last, data.len() as u64);
        }
        assert_eq!(files(&there), ["big.bin", "empty.txt"], "no .part is left");
    }

    #[test]
    fn a_declined_file_is_not_saved() {
        let (here, there) = (test_folder("no-out"), test_folder("no-in"));
        std::fs::write(here.join("a.txt"), "hello").unwrap();
        let (at, other) = receiver(&there, false);
        assert_eq!(send(at, "Laptop", &here.join("a.txt"), &mut |_| panic!("sent anyway")).unwrap(), Sent::Declined);
        assert_eq!(other.join().unwrap().unwrap().1, Received::Declined);
        assert!(files(&there).is_empty());
        assert!(send(at, "Laptop", &here, &mut |_| ()).unwrap_err().to_string().contains("folder"));
    }

    /// Sends these bytes as they are, and gives the receiver's result and its last word.
    fn raw(folder: &Path, bytes: &[u8]) -> (io::Result<(Offer, Received)>, Vec<u8>) {
        let (at, other) = receiver(folder, true);
        let mut line = TcpStream::connect(at).unwrap();
        let _ = line.write_all(bytes);
        line.shutdown(std::net::Shutdown::Write).unwrap();
        let mut said = Vec::new();
        let _ = line.read_to_end(&mut said);
        (other.join().unwrap(), said)
    }

    fn offer(name: &str, size: u64) -> Vec<u8> {
        let mut out = MARK.to_vec();
        write_text(&mut out, "Laptop");
        write_text(&mut out, name);
        out.extend(size.to_le_bytes());
        out
    }

    #[test]
    fn a_broken_file_leaves_nothing_behind() {
        let there = test_folder("broken");
        let cut_off = [&offer("a.txt", 100)[..], b"only this"].concat();
        assert!(raw(&there, &cut_off).0.is_err());
        let damaged = [&offer("a.txt", 5)[..], b"hello", &7u64.to_le_bytes()].concat();
        let (result, said) = raw(&there, &damaged);
        assert!(result.unwrap_err().to_string().contains("damaged"));
        assert_eq!(said, [YES, NO], "the sender must not think that it arrived");
        assert!(raw(&there, b"GET / HTTP/1.1\r\n\r\n").0.is_err());
        let endless = [&MARK[..], &1025u16.to_le_bytes(), &[b'a'; 1025]].concat();
        assert!(raw(&there, &endless).0.unwrap_err().to_string().contains("too long"));
        assert!(files(&there).is_empty());
    }

    #[test]
    fn a_name_may_be_1024_bytes() {
        let text = [&1024u16.to_le_bytes()[..], &[b'a'; 1024]].concat();
        assert_eq!(read_text(&mut &text[..]).unwrap().len(), 1024);
    }

    #[test]
    fn a_name_from_outside_stays_in_the_folder() {
        let there = test_folder("outside");
        let mut sum = Sum::new();
        sum.add(b"x");
        let bytes = [&offer("../../evil.sh", 1)[..], b"x", &sum.0.to_le_bytes()].concat();
        assert_eq!(raw(&there, &bytes).0.unwrap().1, Received::Saved(there.join("evil.sh")));
    }

    #[test]
    fn the_sender_hears_that_it_was_damaged() {
        let here = test_folder("hears");
        std::fs::write(here.join("a.txt"), "hello").unwrap();
        let door = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let at = door.local_addr().unwrap();
        let other = thread::spawn(move || {
            let mut line = door.accept().unwrap().0;
            read_offer(&mut line).unwrap();
            line.write_all(&[YES]).unwrap();
            line.read_exact(&mut [0; 13]).unwrap();
            line.write_all(&[NO]).unwrap();
        });
        assert!(send(at, "Laptop", &here.join("a.txt"), &mut |_| ()).unwrap_err().to_string().contains("damaged"));
        other.join().unwrap();
    }
}
