//! What the part of File-drop that does the work and the screens tell each other.
//!
//! The screens show a [`State`] and send [`Command`]s. An [`Engine`] is whatever does the work: the made-up one,
//! or the background program at the other end of a socket. [`line`] turns both into lines of text for that.

pub mod line;

use std::os::fd::RawFd;
use std::time::Duration;

/// Everything the screens need to know.
#[derive(Clone, Debug, PartialEq)]
pub struct State {
    /// This device's own name.
    pub name: String,
    /// Whether others can send files here.
    pub receiving: bool,
    /// Where received files go, and where they go if nothing was chosen.
    pub folder: String,
    pub downloads: String,
    pub network: Network,
    pub looking: Looking,
    /// The devices that files can be sent to now.
    pub devices: Vec<Device>,
    /// The devices whose symbols were compared, also when they are away.
    pub known: Vec<Device>,
    pub received: Vec<Got>,
    pub transfer: Option<Transfer>,
    /// DEMO: the made-up situation. The real engine has none, and then the list to try them isn't shown.
    pub situation: Option<String>,
}

/// Where devices are looked for. A VPN decides it, see must-have 11 in docs/brief.md.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Network {
    None,
    Home,
    Tailscale,
    OtherVpn,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Looking {
    No,
    /// Nothing is known yet.
    First,
    /// Someone asked to look again.
    Again,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    Computer,
    Laptop,
    Phone,
    Tablet,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Device {
    pub id: String,
    pub name: String,
    pub kind: Kind,
}

#[derive(Clone, Debug, PartialEq)]
pub struct File {
    pub name: String,
    pub bytes: u64,
    /// DEMO: the colour of a made-up photo, in the place of a small picture.
    pub hue: Option<u16>,
}

/// A file that arrived, and from whom.
#[derive(Clone, Debug, PartialEq)]
pub struct Got {
    pub file: File,
    pub from: String,
}

/// The symbols that two new devices compare.
pub const SYMBOLS: [&str; 8] = ["star", "moon", "key", "bell", "house", "cup", "flag", "boat"];

/// One sending or receiving, from comparing symbols to how it ended.
#[derive(Clone, Debug, PartialEq)]
pub struct Transfer {
    pub sending: bool,
    pub with: Device,
    pub files: Vec<File>,
    pub stage: Stage,
    /// Which of [`SYMBOLS`] both screens show, and whether they were confirmed here.
    pub symbols: [u8; 4],
    pub confirmed: bool,
    /// How many bytes are through.
    pub through: u64,
    /// Where received files go. It stays the same once they were accepted.
    pub folder: String,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Stage {
    /// Two devices that never met compare symbols.
    Pair,
    /// The receiver has to accept.
    Ask,
    /// Files are on their way.
    Run,
    Done,
    /// Nobody answered in time.
    Late,
    Declined,
    Stopped,
    /// The connection broke.
    Broke,
    /// The receiver has no room.
    Full,
    /// The symbols were different.
    Different,
}

impl Transfer {
    pub fn live(&self) -> bool {
        matches!(self.stage, Stage::Pair | Stage::Ask | Stage::Run)
    }

    pub fn total(&self) -> u64 {
        total(&self.files)
    }
}

pub fn total(files: &[File]) -> u64 {
    files.iter().map(|f| f.bytes).sum()
}

/// What the screens ask for.
#[derive(Clone, Debug, PartialEq)]
pub enum Command {
    LookAgain,
    /// To the device with this id
    Send(String, Vec<File>),
    /// The answer to the symbols
    Match(bool),
    /// The answer to files that someone wants to send
    Accept(bool),
    Stop,
    /// The ended transfer was seen.
    Close,
    /// Empty for the usual name
    Name(String),
    Receive(bool),
    Folder(String),
    /// The device with this id is a stranger again.
    Remove(String),
    ClearReceived,
    /// DEMO: another made-up situation, "get" for files from someone, or "again" to start afresh
    Try(String),
}

/// Does the work. No call may take long: the screen waits for it.
pub trait Engine {
    fn state(&self) -> &State;

    fn tell(&mut self, command: Command);

    /// Lets time pass. `now` is the time since the start.
    fn at(&mut self, now: Duration);

    /// When the state can change without a command, if that is known. Until then there is nothing to do.
    fn next(&self) -> Option<Duration>;

    /// Something that can be read from when the state may have changed by itself, for an engine that is elsewhere.
    /// It can be another one after every call of [`tell`](Engine::tell) or [`at`](Engine::at).
    fn watch(&self) -> Option<RawFd> {
        None
    }
}

/// Which kind of device File-drop runs on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum On {
    Computer,
    Phone,
}
