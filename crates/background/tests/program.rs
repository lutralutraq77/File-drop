//! Runs the real program, and talks to it as a window does.

use background::{Remote, claim};
use contract::{Command as Ask, Engine, File, Network, Stage, line};
use std::io::{BufRead, BufReader, Error, Read, Write};
use std::os::unix::fs::PermissionsExt;
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// A runtime folder of its own, and the programs that were started in it.
struct Home {
    dir: PathBuf,
    running: Arc<Mutex<Vec<Child>>>,
}

impl Home {
    fn new(name: &str) -> Home {
        let dir = std::env::temp_dir().join(format!("file-drop-{name}-{}", std::process::id()));
        _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        Home { dir, running: Arc::default() }
    }

    fn place(&self) -> PathBuf {
        self.dir.join("file-drop")
    }

    fn program(dir: &Path) -> Command {
        let mut program = Command::new(env!("CARGO_BIN_EXE_file-drop-background"));
        program.env("XDG_RUNTIME_DIR", dir).stdin(Stdio::null());
        program
    }

    fn connect(&self) -> Remote {
        let (dir, running) = (self.dir.clone(), self.running.clone());
        Remote::connect_at(&self.place(), move || {
            running.lock().unwrap().push(Home::program(&dir).spawn()?);
            Ok(())
        })
        .unwrap()
    }

    fn started(&self) -> usize {
        self.running.lock().unwrap().len()
    }

    fn kill(&self) {
        for program in self.running.lock().unwrap().iter_mut() {
            _ = program.kill();
            _ = program.wait();
        }
    }
}

impl Drop for Home {
    fn drop(&mut self) {
        self.kill();
        _ = std::fs::remove_dir_all(&self.dir);
    }
}

fn until(what: &str, mut there: impl FnMut() -> bool) {
    let end = Instant::now() + Duration::from_secs(20);
    while !there() {
        assert!(Instant::now() < end, "no {what}");
        std::thread::sleep(Duration::from_millis(5));
    }
}

fn never() -> std::io::Result<()> {
    Err(Error::other("it must not be started"))
}

fn photo() -> Vec<File> {
    vec![File { name: "Tab\there.jpg".into(), bytes: 1_000_000, hue: None }]
}

#[test]
fn a_command_is_answered_with_what_came_of_it() {
    let home = Home::new("answer");
    let mut window = home.connect();
    assert_eq!(window.state().name, "Desk computer");
    window.tell(Ask::Name("Study".into()));
    assert_eq!(window.state().name, "Study");
    window.tell(Ask::Receive(false));
    assert!(!window.state().receiving);
    assert_eq!(window.next(), None, "news wakes it, not a clock");
}

#[test]
fn every_window_hears_what_changed() {
    let home = Home::new("two");
    let (mut one, mut two) = (home.connect(), home.connect());
    assert_eq!(home.started(), 1, "the second window uses the same program");
    one.tell(Ask::Try("Offline".into()));
    until("news", || {
        two.at(Duration::ZERO);
        two.state().network == Network::None
    });
    two.tell(Ask::Name("Study".into()));
    until("news", || {
        one.at(Duration::ZERO);
        one.state().name == "Study"
    });
}

#[test]
fn a_transfer_goes_on_after_the_window_was_closed() {
    let home = Home::new("closed");
    let mut window = home.connect();
    window.tell(Ask::Send("laptop".into(), photo()));
    assert_eq!(window.state().transfer.as_ref().unwrap().stage, Stage::Ask);
    drop(window);
    let mut window = home.connect();
    assert_eq!(home.started(), 1);
    assert_eq!(window.state().transfer.as_ref().unwrap().files, photo());
    let mut parts = 0;
    until("end", || {
        let before = window.state().clone();
        window.at(Duration::ZERO);
        parts += u32::from(*window.state() != before);
        window.state().transfer.as_ref().unwrap().stage == Stage::Done
    });
    assert!(parts > 5, "the progress comes by itself, {parts} times");
}

#[test]
fn a_window_starts_the_program_again_when_it_ended() {
    let home = Home::new("again");
    let mut window = home.connect();
    window.tell(Ask::Send("laptop".into(), photo()));
    home.kill();
    // It ended soon after its start, so by itself nothing is started, and the sending is over.
    window.at(Duration::ZERO);
    assert_eq!(home.started(), 1);
    assert_eq!(window.state().transfer.as_ref().unwrap().stage, Stage::Broke);
    assert_eq!(window.watch(), None);
    assert!(window.state().devices.is_empty(), "nothing is offered that can't be done");
    window.tell(Ask::Name("Study".into()));
    assert_eq!(home.started(), 2);
    assert!(window.watch().is_some());
    assert_eq!(window.state().name, "Study");
    // The new program knows nothing of the sending. The user still has to hear how it ended, until they close it.
    assert_eq!(window.state().transfer.as_ref().unwrap().stage, Stage::Broke);
    window.tell(Ask::Close);
    assert_eq!(window.state().transfer, None);
    window.tell(Ask::Send("laptop".into(), photo()));
    assert_eq!(window.state().transfer.as_ref().unwrap().stage, Stage::Ask);
}

#[test]
fn a_missing_program_is_not_looked_for_at_every_tap() {
    let home = Home::new("taps");
    let tries = Arc::new(Mutex::new(0));
    let (dir, count, running) = (home.dir.clone(), tries.clone(), home.running.clone());
    let mut window = Remote::connect_at(&home.place(), move || {
        *count.lock().unwrap() += 1;
        if *count.lock().unwrap() > 1 {
            return never();
        }
        running.lock().unwrap().push(Home::program(&dir).spawn()?);
        Ok(())
    })
    .unwrap();
    home.kill();
    for _ in 0..5 {
        window.tell(Ask::Receive(false));
    }
    assert_eq!(*tries.lock().unwrap(), 2);
}

#[test]
fn a_program_that_ran_well_is_started_again_by_itself() {
    let home = Home::new("steady");
    let mut window = home.connect();
    std::thread::sleep(Duration::from_millis(5200));
    window.tell(Ask::Send("laptop".into(), photo()));
    home.kill();
    window.at(Duration::ZERO);
    assert_eq!(window.state().transfer.as_ref().unwrap().stage, Stage::Broke);
    assert_eq!(home.started(), 2);
    assert!(window.watch().is_some());
}

#[test]
fn a_second_program_ends_at_once() {
    let home = Home::new("second");
    let mut window = home.connect();
    let second = Home::program(&home.dir).output().unwrap();
    assert!(second.status.success());
    assert_eq!(String::from_utf8_lossy(&second.stdout), "File-drop is already running.\n");
    window.tell(Ask::Name("Study".into()));
    assert_eq!((window.state().name.as_str(), home.started()), ("Study", 1));
}

#[test]
fn only_this_user_can_reach_it() {
    let home = Home::new("private");
    let _window = home.connect();
    let mode = home.place().metadata().unwrap().permissions().mode();
    assert_eq!(mode & 0o777, 0o700);
}

#[test]
fn without_a_runtime_folder_it_says_why() {
    let run = Home::program(Path::new("")).output().unwrap();
    assert!(!run.status.success());
    assert!(String::from_utf8_lossy(&run.stderr).contains("XDG_RUNTIME_DIR is not set"));
}

#[test]
fn a_window_of_another_version_is_let_go_and_the_others_stay() {
    let home = Home::new("version");
    let mut window = home.connect();
    let mut odd = UnixStream::connect(home.place().join("socket")).unwrap();
    odd.set_read_timeout(Some(Duration::from_secs(20))).unwrap();
    odd.write_all(b"nonsense\n").unwrap();
    let mut all = String::new();
    odd.read_to_string(&mut all).unwrap();
    assert_eq!(all.lines().count(), 1, "the first state, and then the end");
    window.tell(Ask::Name("Study".into()));
    assert_eq!(window.state().name, "Study");
}

#[test]
fn a_window_that_stopped_reading_is_let_go() {
    let home = Home::new("stuck");
    let mut window = home.connect();
    let mut stuck = UnixStream::connect(home.place().join("socket")).unwrap();
    // Every command is answered. None of the answers are read.
    let many = "name\tStudy\n".repeat(100);
    stuck.set_write_timeout(Some(Duration::from_secs(5))).unwrap();
    until("end", || stuck.write_all(many.as_bytes()).is_err());
    window.tell(Ask::Name("Hall".into()));
    assert_eq!((window.state().name.as_str(), home.started()), ("Hall", 1));
}

/// A program that says only what it is told to.
fn puppet(home: &Home, says: impl FnOnce(UnixStream) + Send + 'static) {
    std::fs::create_dir_all(home.place()).unwrap();
    let socket = std::os::unix::net::UnixListener::bind(home.place().join("socket")).unwrap();
    std::thread::spawn(move || says(socket.accept().unwrap().0));
}

#[test]
fn a_program_of_another_version_is_not_understood() {
    let home = Home::new("odd");
    puppet(&home, |mut to| to.write_all(b"0\tstate\twhat\n").unwrap());
    let why = Remote::connect_at(&home.place(), never).err().unwrap();
    assert_eq!(why.to_string(), "it is of another version");
}

#[test]
fn a_state_from_before_the_command_is_not_taken_for_the_answer() {
    let home = Home::new("late");
    let state = home.connect().state().clone();
    home.kill();
    std::fs::remove_file(home.place().join("socket")).unwrap();
    let named = move |name: &str| line::state(&contract::State { name: name.into(), ..state.clone() });
    puppet(&home, move |mut to| {
        writeln!(to, "0\t{}", named("Old")).unwrap();
        let mut heard = String::new();
        BufReader::new(to.try_clone().unwrap()).read_line(&mut heard).unwrap();
        assert_eq!(heard, "receive\tyes\n");
        writeln!(to, "0\t{}", named("Still old")).unwrap();
        // The answer comes in two parts.
        let answer = format!("1\t{}\n", named("New"));
        to.write_all(&answer.as_bytes()[..20]).unwrap();
        std::thread::sleep(Duration::from_millis(100));
        to.write_all(&answer.as_bytes()[20..]).unwrap();
        std::thread::sleep(Duration::from_secs(2));
    });
    let mut window = Remote::connect_at(&home.place(), never).unwrap();
    assert_eq!(window.state().name, "Old");
    window.tell(Ask::Receive(true));
    assert_eq!(window.state().name, "New");
}

#[test]
fn a_silent_program_does_not_hold_the_window_for_long() {
    let home = Home::new("silent");
    puppet(&home, |to| {
        std::thread::sleep(Duration::from_secs(5));
        drop(to);
    });
    let began = Instant::now();
    assert!(Remote::connect_at(&home.place(), never).is_err());
    assert!((900..3000).contains(&began.elapsed().as_millis()), "{:?}", began.elapsed());
}

#[test]
fn a_program_that_does_not_come_up_is_an_error() {
    let home = Home::new("missing");
    let began = Instant::now();
    assert!(Remote::connect_at(&home.place(), || Ok(())).is_err());
    assert!((2900..6000).contains(&began.elapsed().as_millis()), "{:?}", began.elapsed());
    assert_eq!(Remote::connect_at(&home.place(), never).err().unwrap().to_string(), "it must not be started");
}

#[test]
fn the_place_is_free_again_after_the_program_was_killed() {
    let home = Home::new("free");
    drop(home.connect());
    assert!(claim(&home.place()).unwrap().is_none());
    home.kill();
    assert!(home.place().join("socket").exists(), "it was left behind");
    assert!(claim(&home.place()).unwrap().is_some());
}

/// Must-have 13: next to no memory, and asleep while nothing happens.
#[test]
fn it_waits_without_using_the_processor() {
    let home = Home::new("idle");
    let _window = home.connect();
    std::thread::sleep(Duration::from_millis(300));
    let id = home.running.lock().unwrap()[0].id();
    let read = |file: &str| std::fs::read_to_string(format!("/proc/{id}/{file}")).unwrap();
    let wakes = || {
        let threads = std::fs::read_dir(format!("/proc/{id}/task")).unwrap();
        let count = |t: std::fs::DirEntry| {
            let status = std::fs::read_to_string(t.path().join("status")).unwrap();
            let line = status.lines().find(|l| l.starts_with("voluntary_ctxt_switches")).unwrap().to_string();
            line.split_whitespace().last().unwrap().parse::<u64>().unwrap()
        };
        threads.map(|t| count(t.unwrap())).sum::<u64>()
    };
    let before = wakes();
    std::thread::sleep(Duration::from_secs(2));
    assert_eq!(wakes(), before, "it woke up");
    let status = read("status");
    let memory = status.lines().find(|l| l.starts_with("VmRSS")).unwrap();
    let kb: u64 = memory.split_whitespace().nth(1).unwrap().parse().unwrap();
    assert!(kb < 10_000, "{memory}");
    println!("{memory}");
}
