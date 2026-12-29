//! The commands. With `--app` they speak in short lines with tabs, for the Android app that runs this program.

use std::io::{self, BufRead, IsTerminal, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpListener, UdpSocket};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::mpsc::{self, Receiver};
use std::time::{Duration, Instant};

use file_drop::find::{self, Device, Way};
use file_drop::transfer::{self, Offer, Received, Sent, TO_ANSWER};
use file_drop::{PORT, tidy};

const HELP: &str = "\
Send files between devices on the same Wi-Fi.

  file-drop listen              be ready to receive, until you press Ctrl+C
  file-drop find                show the devices that are ready
  file-drop send FILE           send a file to the device that is ready
  file-drop check [TIMES]       look for devices again and again (10 times), and count how often each is found

  --to NAME       (send) which device, if there are several. Part of its name is enough
  --at ADDRESS    (send) where it is, such as 192.168.1.20, without looking for it
  --name NAME     what this device is called
  --folder PATH   (listen) where files go. Otherwise your Downloads
  --port NUMBER   another port than 47816, on both devices
";

/// How long to look for devices.
const LOOK: Duration = Duration::from_secs(3);

#[derive(Default)]
struct Options {
    words: Vec<String>,
    to: Option<String>,
    at: Option<String>,
    name: Option<String>,
    folder: Option<PathBuf>,
    port: Option<u16>,
    app: bool,
}

fn read_options(mut given: impl Iterator<Item = String>) -> Result<Options, String> {
    let mut o = Options::default();
    while let Some(word) = given.next() {
        let mut value = || given.next().ok_or(format!("{word} needs something after it"));
        match word.as_str() {
            "--to" => o.to = Some(value()?),
            "--at" => o.at = Some(value()?),
            "--name" => o.name = Some(value()?),
            "--folder" => o.folder = Some(value()?.into()),
            "--port" => o.port = Some(value()?.parse().map_err(|_| "the port must be a number up to 65535")?),
            "--app" => o.app = true,
            odd if odd.starts_with("--") => return Err(format!("there is no option {odd}")),
            _ => o.words.push(word),
        }
    }
    Ok(o)
}

fn main() -> ExitCode {
    let done = read_options(std::env::args().skip(1)).and_then(|o| {
        let words: Vec<&str> = o.words.iter().map(String::as_str).collect();
        match words[..] {
            ["listen"] => listen(&o),
            ["find"] => look(&o),
            ["send", file] => send(&o, Path::new(file)),
            ["check"] => check(&o, 10),
            ["check", times] => check(&o, times.parse().map_err(|_| "how many times must be a number")?),
            _ => {
                print!("{HELP}");
                Ok(())
            }
        }
    });
    match done {
        Ok(()) => ExitCode::SUCCESS,
        Err(why) => {
            eprintln!("{why}");
            ExitCode::FAILURE
        }
    }
}

/// Whoever reads this may be gone, which is no reason to crash.
fn say(text: &str) {
    let mut out = io::stdout().lock();
    let _ = writeln!(out, "{text}").and_then(|()| out.flush());
}

fn own_name(o: &Options) -> String {
    let computer = || std::fs::read_to_string("/proc/sys/kernel/hostname").unwrap_or_default();
    tidy(&o.name.clone().unwrap_or_else(computer))
}

fn downloads() -> PathBuf {
    let home = PathBuf::from(std::env::var_os("HOME").unwrap_or_default());
    let folder = home.join("Downloads");
    if folder.is_dir() { folder } else { home }
}

fn size(bytes: u64) -> String {
    match bytes {
        0..1_000 => format!("{bytes} bytes"),
        1_000..1_000_000 => format!("{:.0} kB", bytes as f64 / 1e3),
        1_000_000..1_000_000_000 => format!("{:.1} MB", bytes as f64 / 1e6),
        _ => format!("{:.2} GB", bytes as f64 / 1e9),
    }
}

/// Shows how far a file is, a few times a second.
fn progress(app: bool, total: u64) -> impl FnMut(u64) {
    let mut shown = Instant::now();
    move |done| {
        if done < total && shown.elapsed() < Duration::from_millis(250) {
            return;
        }
        shown = Instant::now();
        if app {
            say(&format!("PROGRESS\t{done}\t{total}"));
        } else if io::stdout().is_terminal() {
            print!("\r  {} of {}   ", size(done), size(total));
            let _ = io::stdout().flush();
        }
    }
}

fn speed(bytes: u64, took: Duration) -> String {
    format!(
        "{} in {:.1} s, {:.1} MB/s",
        size(bytes),
        took.as_secs_f64(),
        bytes as f64 / 1e6 / took.as_secs_f64().max(0.001)
    )
}

fn listen(o: &Options) -> Result<(), String> {
    let folder = o.folder.clone().unwrap_or_else(downloads);
    std::fs::create_dir_all(&folder).map_err(|e| format!("can't use the folder {}: {e}", folder.display()))?;
    let port = o.port.unwrap_or(PORT);
    let taken = |e| format!("can't use port {port}: {e}. Is File-drop running already?");
    let door = TcpListener::bind((Ipv4Addr::UNSPECIFIED, port)).map_err(taken)?;
    let socket = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, port)).map_err(taken)?;
    let name = own_name(o);
    let shown = name.clone();
    std::thread::spawn(move || {
        eprintln!("Other devices can't find this one any more: {}", find::be_found(&socket, port, &shown));
        std::process::exit(1);
    });
    let answers = typed(o.app);
    if o.app {
        say("READY");
    } else {
        say(&format!("Ready as \"{name}\". Files go to {}. Press Ctrl+C to stop.", folder.display()));
    }
    for (number, line) in door.incoming().enumerate() {
        let Ok(line) = line else { continue };
        let (mut start, mut bar) = (None, None);
        let mut accept = |offer: &Offer| asked(o.app, number, offer, &answers);
        let mut moved = |offer: &Offer, done| {
            start.get_or_insert_with(Instant::now);
            bar.get_or_insert_with(|| progress(o.app, offer.size))(done);
        };
        let result = transfer::receive(line, &folder, &mut accept, &mut moved);
        let took = start.map_or(Duration::ZERO, |s: Instant| s.elapsed());
        match (result, o.app) {
            (Ok((_, Received::Saved(path))), true) => say(&format!("SAVED\t{}", path.display())),
            (Ok((offer, Received::Saved(path))), false) => {
                say(&format!("\nSaved {} ({})", path.display(), speed(offer.size, took)))
            }
            (Ok(_), true) => say("DECLINED"),
            (Ok(_), false) => say("Declined."),
            (Err(e), true) => say(&format!("FAILED\t{e}")),
            (Err(e), false) => say(&format!("\nIt didn't work: {e}")),
        }
    }
    Ok(())
}

/// What is typed, line by line. The app keeps this open while it runs, so its end means that the app is gone.
fn typed(app: bool) -> Receiver<String> {
    let (tell, hear) = mpsc::channel();
    std::thread::spawn(move || {
        for line in io::stdin().lock().lines().map_while(Result::ok) {
            if tell.send(line).is_err() {
                return;
            }
        }
        if app {
            std::process::exit(0);
        }
    });
    hear
}

fn asked(app: bool, number: usize, offer: &Offer, answers: &Receiver<String>) -> bool {
    // Something typed earlier isn't an answer to this.
    while answers.try_recv().is_ok() {}
    if app {
        say(&format!("ASK\t{number}\t{}\t{}\t{}", offer.from, offer.size, offer.file));
    } else {
        say(&format!(
            "\n{} wants to send {} ({}). Accept? Type y or n, then Enter:",
            offer.from,
            offer.file,
            size(offer.size)
        ));
    }
    let end = Instant::now() + TO_ANSWER;
    while let Ok(line) = answers.recv_timeout(end.saturating_duration_since(Instant::now())) {
        if let Some(yes) = meaning(app, number, &line) {
            return yes;
        }
    }
    false
}

/// Yes, no, or neither. The app says which question it answers, as someone can tap an old one.
fn meaning(app: bool, number: usize, line: &str) -> Option<bool> {
    let line = line.trim().to_lowercase();
    let word = if app { line.strip_suffix(&format!(" {number}"))? } else { &line };
    match word {
        "y" | "yes" => Some(true),
        "n" | "no" => Some(false),
        _ => None,
    }
}

fn search(o: &Options) -> Result<Vec<Device>, String> {
    find::find(o.port.unwrap_or(PORT), LOOK).map_err(|e| format!("can't look for devices: {e}"))
}

fn look(o: &Options) -> Result<(), String> {
    let found = search(o)?;
    for d in &found {
        if o.app {
            say(&format!("FOUND\t{}\t{}", d.at, d.name));
        } else {
            say(&format!("{}  at {}, found in {} ms", d.name, d.at, d.took.as_millis()));
        }
    }
    if found.is_empty() && !o.app {
        say("Nobody is ready. Is the other device on the same Wi-Fi, and receiving?");
    }
    Ok(())
}

fn send(o: &Options, file: &Path) -> Result<(), String> {
    let at = match &o.at {
        Some(typed) => address(typed, o.port.unwrap_or(PORT)).ok_or(format!("{typed} isn't an address"))?,
        None => pick(&search(o)?, o.to.as_deref())?.at,
    };
    if !o.app {
        say("Asking the other device...");
    }
    let total = std::fs::metadata(file).map_err(|e| format!("can't read {}: {e}", file.display()))?.len();
    let mut bar = progress(o.app, total);
    let mut start = None;
    let sent = transfer::send(at, &own_name(o), file, &mut |done| {
        start.get_or_insert_with(Instant::now);
        bar(done);
    });
    let took = start.map_or(Duration::ZERO, |s| s.elapsed());
    match sent.map_err(|e| format!("it didn't work: {e}"))? {
        Sent::Arrived if o.app => say("ARRIVED"),
        Sent::Declined if o.app => say("DECLINED"),
        Sent::Arrived => say(&format!("\nArrived: {}", speed(total, took))),
        Sent::Declined => say("They declined it."),
    }
    Ok(())
}

fn address(typed: &str, port: u16) -> Option<SocketAddr> {
    typed.parse().ok().or_else(|| typed.parse::<Ipv4Addr>().ok().map(|ip| (ip, port).into()))
}

/// The one device that is meant.
fn pick<'a>(found: &'a [Device], name: Option<&str>) -> Result<&'a Device, String> {
    let fits = |d: &&Device| name.is_none_or(|n| d.name.to_lowercase().contains(&n.to_lowercase()));
    match found.iter().filter(fits).collect::<Vec<_>>()[..] {
        [one] => Ok(one),
        [] => Err("Nobody is ready. Is the other device on the same Wi-Fi, and receiving?".to_string()),
        ref several => {
            let names: Vec<&str> = several.iter().map(|d| d.name.as_str()).collect();
            Err(format!("Several devices are ready: {}. Say which with --to NAME", names.join(", ")))
        }
    }
}

fn check(o: &Options, times: usize) -> Result<(), String> {
    let mut all = Vec::new();
    for n in 1..=times {
        let found = search(o)?;
        let names: Vec<&str> = found.iter().map(|d| d.name.as_str()).collect();
        say(&format!("{n} of {times}: {}", if names.is_empty() { "nobody".to_string() } else { names.join(", ") }));
        all.extend(found);
    }
    say(&summary(times, &all));
    Ok(())
}

/// How often each device was found, how fast, and which kind of question reached it.
fn summary(times: usize, all: &[Device]) -> String {
    let mut names: Vec<&str> = all.iter().map(|d| d.name.as_str()).collect();
    names.sort();
    names.dedup();
    if names.is_empty() {
        return "RESULT: nobody was found".to_string();
    }
    let one = |name: &&str| {
        let mut its: Vec<&Device> = all.iter().filter(|d| d.name == *name).collect();
        its.sort_by_key(|d| d.took);
        let everyone = its.iter().filter(|d| d.way == Way::Everyone).count();
        let (middle, slowest) = (its[its.len() / 2].took.as_millis(), its[its.len() - 1].took.as_millis());
        let ways = format!("{everyone} by asking everyone, {} by asking directly", its.len() - everyone);
        format!(
            "RESULT: {name} found {} of {times} times, usually in {middle} ms, at most {slowest} ms ({ways})",
            its.len()
        )
    };
    names.iter().map(one).collect::<Vec<_>>().join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn device(name: &str, way: Way, ms: u64) -> Device {
        Device { name: name.to_string(), at: ([10, 0, 0, 1], 5).into(), way, took: Duration::from_millis(ms) }
    }

    fn options(line: &str) -> Result<Options, String> {
        read_options(line.split(' ').map(String::from))
    }

    #[test]
    fn options_are_read() {
        let o = options("send a.txt --to Pixel --at 1.2.3.4 --name Me --folder /x --port 99 --app").unwrap();
        assert_eq!(o.words, ["send", "a.txt"]);
        assert_eq!((o.to.unwrap(), o.at.unwrap(), o.name.unwrap()), ("Pixel".into(), "1.2.3.4".into(), "Me".into()));
        assert_eq!((o.folder.unwrap(), o.port, o.app), (PathBuf::from("/x"), Some(99), true));
        assert!(options("send --to").err().unwrap().contains("--to needs"));
        assert!(options("listen --port 70000").is_err());
        assert!(options("listen --loud").err().unwrap().contains("--loud"));
    }

    #[test]
    fn an_answer_counts_for_its_own_question() {
        assert_eq!(
            (meaning(false, 0, " Y "), meaning(false, 0, "no"), meaning(false, 0, "")),
            (Some(true), Some(false), None)
        );
        assert_eq!((meaning(true, 12, "yes 12"), meaning(true, 12, "no 12")), (Some(true), Some(false)));
        assert_eq!((meaning(true, 12, "yes 2"), meaning(true, 12, "yes")), (None, None));
    }

    #[test]
    fn the_right_device_is_picked() {
        let found = [device("Pixel 9", Way::Direct, 1), device("Tablet", Way::Direct, 1)];
        assert_eq!(pick(&found, Some("pixel")).unwrap().name, "Pixel 9");
        assert_eq!(pick(&found[1..], None).unwrap().name, "Tablet");
        assert!(pick(&found, None).unwrap_err().contains("Pixel 9, Tablet"));
        assert!(pick(&found, Some("Laptop")).unwrap_err().contains("Nobody"));
    }

    #[test]
    fn addresses_may_have_a_port() {
        assert_eq!(address("192.168.1.2", 7), Some(([192, 168, 1, 2], 7).into()));
        assert_eq!(address("192.168.1.2:80", 7), Some(([192, 168, 1, 2], 80).into()));
        assert_eq!(address("phone", 7), None);
    }

    #[test]
    fn numbers_are_shown_for_people() {
        let shown = [999, 1_000, 999_000, 1_000_000, 2_500_000_000].map(size);
        assert_eq!(shown, ["999 bytes", "1 kB", "999 kB", "1.0 MB", "2.50 GB"]);
        assert_eq!(speed(10_000_000, Duration::from_secs(2)), "10.0 MB in 2.0 s, 5.0 MB/s");
    }

    #[test]
    fn the_summary_counts() {
        let all = [
            device("Pixel", Way::Everyone, 30),
            device("Pixel", Way::Direct, 10),
            device("Pixel", Way::Direct, 20),
            device("Tablet", Way::Direct, 5),
        ];
        assert_eq!(
            summary(4, &all),
            "RESULT: Pixel found 3 of 4 times, usually in 20 ms, at most 30 ms (1 by asking everyone, 2 by asking directly)\n\
             RESULT: Tablet found 1 of 4 times, usually in 5 ms, at most 5 ms (0 by asking everyone, 1 by asking directly)"
        );
        assert_eq!(summary(4, &[]), "RESULT: nobody was found");
    }
}
