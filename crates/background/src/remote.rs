use crate::place;
use contract::{Command, Engine, Looking, Stage, State, Transfer, line};
use std::io::{Error, ErrorKind, Read, Result, Write};
use std::os::fd::{AsRawFd, RawFd};
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, Instant};

/// How long the background program may take to start, and to answer.
const STARTING: Duration = Duration::from_secs(3);
const ANSWERING: Duration = Duration::from_secs(1);
/// A program that ended sooner than this isn't started again by itself.
const STEADY: Duration = Duration::from_secs(5);

/// The engine in the background program, as a window sees it.
pub struct Remote {
    place: PathBuf,
    start: Box<dyn Fn() -> Result<()>>,
    link: Option<Link>,
    state: State,
    /// A transfer that ended together with the program. The next program doesn't know of it, but the user has to.
    broken: Option<Transfer>,
    /// When looking for the program last failed.
    failed: Option<Instant>,
}

impl Remote {
    /// Finds the background program, or starts it with `start`.
    pub fn connect(start: impl Fn() -> Result<()> + 'static) -> Result<Remote> {
        Remote::connect_at(&place()?, start)
    }

    pub fn connect_at(place: &Path, start: impl Fn() -> Result<()> + 'static) -> Result<Remote> {
        let (link, state) = Link::open(place, &start)?;
        Ok(Remote { place: place.into(), start: Box::new(start), link: Some(link), state, broken: None, failed: None })
    }

    /// The program is gone, or can't be understood. If `again`, looks for it or starts it once more.
    fn lost(&mut self, again: bool) {
        self.link = None;
        if let Some(t) = self.state.transfer.as_mut().filter(|t| t.live()) {
            t.stage = Stage::Broke;
            self.broken = Some(t.clone());
        }
        if again {
            match Link::open(&self.place, &self.start) {
                Ok((link, state)) => {
                    (self.link, self.failed) = (Some(link), None);
                    self.take(state);
                    return;
                }
                Err(_) => self.failed = Some(Instant::now()),
            }
        }
        // Nobody knows what is there now, so nothing is offered.
        self.state.devices.clear();
        self.state.looking = Looking::First;
    }

    fn take(&mut self, state: State) {
        self.state = state;
        if self.state.transfer.is_some() {
            self.broken = None;
        }
        if let Some(broken) = &self.broken {
            self.state.transfer = Some(broken.clone());
        }
    }
}

impl Engine for Remote {
    fn state(&self) -> &State {
        &self.state
    }

    /// Sends the command and waits for what came of it, so that the next screen already shows it.
    fn tell(&mut self, command: Command) {
        if matches!(command, Command::Close | Command::Try(_)) && self.broken.take().is_some() {
            self.state.transfer = None;
        }
        // Each try holds the window up, so not on every tap.
        if self.link.is_none() && self.failed.is_none_or(|at| at.elapsed() > STEADY) {
            self.lost(true);
        }
        let Some(link) = &mut self.link else { return };
        match link.tell(&command) {
            Ok(state) => self.take(state),
            // It isn't sent again: it may have been carried out already.
            Err(_) => self.lost(true),
        }
    }

    fn at(&mut self, _: Duration) {
        let Some(link) = &mut self.link else { return };
        match link.news() {
            Ok(Some(state)) => self.take(state),
            Ok(None) => {}
            Err(_) => {
                let steady = link.since.elapsed() > STEADY;
                self.lost(steady);
            }
        }
    }

    fn next(&self) -> Option<Duration> {
        None
    }

    fn watch(&self) -> Option<RawFd> {
        self.link.as_ref().map(|l| l.stream.as_raw_fd())
    }
}

struct Link {
    stream: UnixStream,
    since: Instant,
    /// How many commands were sent.
    sent: u64,
    /// The start of a line that isn't complete yet.
    rest: Vec<u8>,
}

impl Link {
    fn open(place: &Path, start: &dyn Fn() -> Result<()>) -> Result<(Link, State)> {
        let socket = place.join("socket");
        let stream = match UnixStream::connect(&socket) {
            Ok(stream) => stream,
            Err(_) => {
                start()?;
                let end = Instant::now() + STARTING;
                loop {
                    match UnixStream::connect(&socket) {
                        Ok(stream) => break stream,
                        Err(why) if Instant::now() > end => return Err(why),
                        Err(_) => thread::sleep(Duration::from_millis(5)),
                    }
                }
            }
        };
        stream.set_write_timeout(Some(ANSWERING))?;
        let mut link = Link { stream, since: Instant::now(), sent: 0, rest: vec![] };
        let state = link.answer()?;
        Ok((link, state))
    }

    fn tell(&mut self, command: &Command) -> Result<State> {
        self.stream.write_all((line::command(command) + "\n").as_bytes())?;
        self.sent += 1;
        self.answer()
    }

    /// Waits for the state after everything that was sent.
    fn answer(&mut self) -> Result<State> {
        let end = Instant::now() + ANSWERING;
        loop {
            let left = end.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return Err(ErrorKind::TimedOut.into());
            }
            self.stream.set_nonblocking(false)?;
            self.stream.set_read_timeout(Some(left))?;
            self.read()?;
            if let Some((handled, state)) = self.newest()?
                && handled == self.sent
            {
                return Ok(state);
            }
        }
    }

    /// What came in by itself, without waiting.
    fn news(&mut self) -> Result<Option<State>> {
        self.stream.set_nonblocking(true)?;
        let read = loop {
            match self.read() {
                Ok(()) => {}
                Err(why) if why.kind() == ErrorKind::WouldBlock => break Ok(()),
                Err(why) => break Err(why),
            }
        };
        self.stream.set_nonblocking(false)?;
        read?;
        Ok(self.newest()?.map(|(_, state)| state))
    }

    fn read(&mut self) -> Result<()> {
        let mut some = [0; 8192];
        match self.stream.read(&mut some) {
            Ok(0) => Err(ErrorKind::UnexpectedEof.into()),
            Ok(n) => {
                self.rest.extend(&some[..n]);
                Ok(())
            }
            Err(why) if why.kind() == ErrorKind::Interrupted => Ok(()),
            Err(why) => Err(why),
        }
    }

    /// The last complete line, taken out with everything before it.
    fn newest(&mut self) -> Result<Option<(u64, State)>> {
        let Some(end) = self.rest.iter().rposition(|b| *b == b'\n') else { return Ok(None) };
        let lines: Vec<u8> = self.rest.drain(..=end).collect();
        let last = lines[..end].rsplit(|b| *b == b'\n').next().unwrap_or_default();
        let read = std::str::from_utf8(last).ok().and_then(|l| l.split_once('\t'));
        let read = read.and_then(|(n, state)| Some((n.parse().ok()?, line::read_state(state)?)));
        read.map(Some).ok_or_else(|| Error::new(ErrorKind::InvalidData, "it is of another version"))
    }
}
