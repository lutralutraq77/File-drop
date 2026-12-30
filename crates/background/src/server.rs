use contract::{Command, Engine, line};
use std::fs::{DirBuilder, File, TryLockError};
use std::io::{BufRead, BufReader, Result, Write};
use std::os::unix::fs::DirBuilderExt;
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::Path;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::thread;
use std::time::{Duration, Instant};

/// A window that doesn't read for this long is let go. It can come back.
/// It is much shorter than a window waits for an answer: the others wait as long.
const PATIENCE: Duration = Duration::from_millis(200);
/// The threads only copy lines.
const STACK: usize = 128 * 1024;

/// The socket, and the lock that says that this program is the one behind it.
pub struct Claimed {
    socket: UnixListener,
    _lock: File,
}

/// Takes the place, or gives nothing if a running program has it.
pub fn claim(folder: &Path) -> Result<Option<Claimed>> {
    DirBuilder::new().recursive(true).mode(0o700).create(folder)?;
    // Not emptied yet: until the lock is ours, what is in it is about the other program.
    let mut lock = File::options().write(true).create(true).truncate(false).open(folder.join("lock"))?;
    match lock.try_lock() {
        Ok(()) => {}
        Err(TryLockError::WouldBlock) => return Ok(None),
        Err(TryLockError::Error(why)) => return Err(why),
    }
    // For `linux/install.sh`, which has to end this program before an update.
    lock.set_len(0)?;
    writeln!(lock, "{}", std::process::id())?;
    // With the lock in hand, a socket that is still there belongs to a program that has ended.
    let path = folder.join("socket");
    if path.symlink_metadata().is_ok() {
        std::fs::remove_file(&path)?;
    }
    Ok(Some(Claimed { socket: UnixListener::bind(path)?, _lock: lock }))
}

enum Event {
    Opened(UnixStream),
    /// What the window with this number said, or nothing if it is gone.
    Heard(u64, Option<Command>),
}

struct Window {
    id: u64,
    to: UnixStream,
    /// How many commands were handled.
    handled: u64,
}

pub struct Server {
    engine: Box<dyn Engine>,
    started: Instant,
    windows: Vec<Window>,
    /// How many windows there have been.
    opened: u64,
    /// What every window was told last.
    told: String,
    events: Receiver<Event>,
    tell: Sender<Event>,
    claimed: Claimed,
}

impl Server {
    pub fn new(claimed: Claimed, engine: Box<dyn Engine>) -> Server {
        let (tell, events) = mpsc::channel();
        let told = line::state(engine.state());
        Server { engine, started: Instant::now(), windows: vec![], opened: 0, told, events, tell, claimed }
    }

    pub fn run(mut self) -> Result<()> {
        let (socket, tell) = (self.claimed.socket.try_clone()?, self.tell.clone());
        thread::Builder::new().stack_size(STACK).spawn(move || {
            for stream in socket.incoming() {
                match stream {
                    Ok(stream) => {
                        if tell.send(Event::Opened(stream)).is_err() {
                            return;
                        }
                    }
                    // Such as too many open files. Trying again at once would keep the processor busy.
                    Err(_) => thread::sleep(Duration::from_secs(1)),
                }
            }
        })?;
        loop {
            let event = match self.engine.next() {
                Some(next) => match self.events.recv_timeout(next.saturating_sub(self.started.elapsed())) {
                    Ok(event) => Some(event),
                    Err(RecvTimeoutError::Timeout) => None,
                    Err(RecvTimeoutError::Disconnected) => return Ok(()),
                },
                None => Some(self.events.recv().expect("this program holds the other end")),
            };
            self.engine.at(self.started.elapsed());
            match event {
                Some(Event::Opened(stream)) => self.welcome(stream),
                Some(Event::Heard(id, command)) => self.hear(id, command),
                None => {}
            }
            self.spread();
        }
    }

    fn welcome(&mut self, to: UnixStream) {
        self.opened += 1;
        let (id, tell) = (self.opened, self.tell.clone());
        let Ok(from) = to.try_clone() else { return };
        let listen = move || {
            for line in BufReader::new(from).lines().map_while(Result::ok) {
                // A window that says something else is of another version, and can't be served.
                let Some(command) = line::read_command(&line) else { break };
                if tell.send(Event::Heard(id, Some(command))).is_err() {
                    return;
                }
            }
            _ = tell.send(Event::Heard(id, None));
        };
        if to.set_write_timeout(Some(PATIENCE)).is_err()
            || thread::Builder::new().stack_size(STACK).spawn(listen).is_err()
        {
            return;
        }
        let mut window = Window { id, to, handled: 0 };
        if window.say(&line::state(self.engine.state())) {
            self.windows.push(window);
        }
    }

    fn hear(&mut self, id: u64, command: Option<Command>) {
        let Some(at) = self.windows.iter().position(|w| w.id == id) else { return };
        let Some(command) = command else {
            self.windows.remove(at);
            return;
        };
        self.engine.tell(command);
        let state = line::state(self.engine.state());
        self.windows[at].handled += 1;
        if !self.windows[at].say(&state) {
            self.windows.remove(at);
        }
        // This window has it now. The others need it only if something changed.
        if state != self.told {
            self.windows.retain_mut(|w| w.id == id || w.say(&state));
            self.told = state;
        }
    }

    /// Tells every window what changed by itself.
    fn spread(&mut self) {
        // Nobody to tell, so nothing to write out.
        if self.windows.is_empty() {
            return;
        }
        let state = line::state(self.engine.state());
        if state != self.told {
            self.windows.retain_mut(|w| w.say(&state));
            self.told = state;
        }
    }
}

impl Window {
    /// Whether it is still there. If not, its thread ends too.
    fn say(&mut self, state: &str) -> bool {
        let there = self.to.write_all(format!("{}\t{state}\n", self.handled).as_bytes()).is_ok();
        if !there {
            _ = self.to.shutdown(std::net::Shutdown::Both);
        }
        there
    }
}
