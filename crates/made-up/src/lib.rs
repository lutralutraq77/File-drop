//! DEMO: an engine that makes everything up, so that the screens can be used before the real one is there.
//!
//! It follows the same rules as the real one has to: symbols first, nothing without a yes, and a transfer that ends.

mod data;

pub use data::{Situation, files, folders};

use contract::{Command, Device, Engine, File, Got, Looking, Network, On, SYMBOLS, Stage, State, Transfer};
use std::time::Duration;

/// How long looking takes, how long the other device takes to answer, and when a question runs out.
const LOOKING: Duration = Duration::from_millis(1500);
const ANSWERS_AFTER: Duration = Duration::from_millis(1500);
const RUNS_OUT_AFTER: Duration = Duration::from_secs(7);

pub struct MadeUp {
    on: On,
    now: Duration,
    situation: Situation,
    looking_until: Option<Duration>,
    /// When the transfer last went on: to asking, or to sending.
    since: Duration,
    /// Whether the other device said that the symbols match, now or an earlier time.
    other_confirmed: bool,
    state: State,
}

impl MadeUp {
    pub fn new(on: On) -> MadeUp {
        let downloads = data::folders(on)[0].clone();
        let mut new = MadeUp {
            on,
            now: Duration::ZERO,
            situation: Situation::Home,
            looking_until: None,
            since: Duration::ZERO,
            other_confirmed: false,
            state: State {
                name: own_name(on).into(),
                receiving: true,
                folder: downloads.clone(),
                downloads,
                network: Network::Home,
                looking: Looking::No,
                devices: vec![],
                known: vec![],
                received: data::received(on),
                transfer: None,
                situation: None,
            },
        };
        new.meet("laptop");
        new.look_around();
        new
    }

    /// As if its symbols had been compared. The devices keep their usual order.
    pub fn meet(&mut self, id: &str) {
        let known = |d: &Device| d.id == id || self.state.known.contains(d);
        self.state.known = data::devices(self.on, Situation::Home).into_iter().filter(known).collect();
    }

    /// What the situation and the time make of the network and the devices.
    fn look_around(&mut self) {
        self.state.situation = Some(format!("{:?}", self.situation));
        self.state.devices = data::devices(self.on, self.situation);
        self.state.network = match self.situation {
            Situation::Offline => Network::None,
            Situation::Tailscale => Network::Tailscale,
            Situation::Vpn => Network::OtherVpn,
            _ => Network::Home,
        };
        self.state.looking = match self.situation {
            Situation::Looking => Looking::First,
            _ if self.looking_until.is_some() => Looking::Again,
            _ => Looking::No,
        };
    }

    fn begin(&mut self, sending: bool, with: Device, files: Vec<File>) {
        if self.state.transfer.as_ref().is_some_and(Transfer::live) {
            return;
        }
        let known = self.state.known.contains(&with);
        self.since = self.now;
        self.other_confirmed = known;
        self.state.transfer = Some(Transfer {
            sending,
            with,
            files,
            stage: if known { Stage::Ask } else { Stage::Pair },
            symbols: symbols(self.now.as_nanos() as u64),
            confirmed: known,
            through: 0,
            folder: String::new(),
        });
    }

    fn answer(&mut self, command: &Command) {
        let full = self.situation == Situation::Full;
        let Some(t) = &mut self.state.transfer else { return };
        match (command, t.stage) {
            (Command::Match(true), Stage::Pair) => t.confirmed = true,
            (Command::Match(false), Stage::Pair) => t.stage = Stage::Different,
            (Command::Accept(true), Stage::Ask) if !t.sending => {
                t.folder.clone_from(&self.state.folder);
                t.stage = if full { Stage::Full } else { Stage::Run };
                self.since = self.now;
            }
            (Command::Accept(false), Stage::Ask) if !t.sending => t.stage = Stage::Declined,
            (Command::Stop, _) if t.live() => t.stage = Stage::Stopped,
            _ => {}
        }
        self.go_on();
    }

    /// The made-up other device, and the made-up connection.
    fn go_on(&mut self) {
        let waited = self.now.saturating_sub(self.since);
        let silent = self.situation == Situation::Silent;
        let answers = waited >= ANSWERS_AFTER && !silent;
        let Some(t) = &mut self.state.transfer else { return };
        if silent && waited >= RUNS_OUT_AFTER && matches!(t.stage, Stage::Pair | Stage::Ask) {
            t.stage = Stage::Late;
        }
        match t.stage {
            Stage::Pair => {
                self.other_confirmed |= answers;
                if t.confirmed && self.other_confirmed {
                    t.stage = Stage::Ask;
                    self.since = self.now;
                    let id = t.with.id.clone();
                    self.meet(&id);
                }
            }
            Stage::Ask if t.sending && answers => {
                t.stage = if self.situation == Situation::Full { Stage::Full } else { Stage::Run };
                self.since = self.now;
            }
            Stage::Run => {
                let part = (waited.as_secs_f64() / lasts(t).as_secs_f64()).min(1.0);
                t.through = (t.total() as f64 * part) as u64;
                if self.situation == Situation::Breaks && part > 0.55 {
                    t.stage = Stage::Broke;
                } else if part >= 1.0 {
                    t.stage = Stage::Done;
                    if !t.sending {
                        let new = t.files.iter().map(|f| Got { file: f.clone(), from: t.with.name.clone() });
                        self.state.received.splice(0..0, new);
                    }
                }
            }
            _ => {}
        }
    }

    fn pretend(&mut self, what: &str) {
        match what {
            "again" => *self = MadeUp { now: self.now, ..MadeUp::new(self.on) },
            "get" => {
                self.state.transfer = None;
                let from = data::devices(self.on, Situation::Home).remove(0);
                self.begin(false, from, data::incoming(self.on));
            }
            _ => {
                if let Some((s, _)) = Situation::ALL.iter().find(|(s, _)| format!("{s:?}") == what) {
                    self.situation = *s;
                    self.state.transfer = None;
                }
            }
        }
    }
}

impl Engine for MadeUp {
    fn state(&self) -> &State {
        &self.state
    }

    fn tell(&mut self, command: Command) {
        match command {
            Command::LookAgain => self.looking_until = Some(self.now + LOOKING),
            Command::Send(to, files) => {
                if let Some(device) = self.state.devices.iter().find(|d| d.id == to).cloned() {
                    self.begin(true, device, files);
                }
            }
            Command::Match(_) | Command::Accept(_) | Command::Stop => self.answer(&command),
            Command::Close => self.state.transfer = self.state.transfer.take().filter(Transfer::live),
            Command::Name(name) if name.is_empty() => self.state.name = own_name(self.on).into(),
            Command::Name(name) => self.state.name = name.chars().take(24).collect(),
            Command::Receive(on) => self.state.receiving = on,
            Command::Folder(folder) => self.state.folder = folder,
            Command::Remove(id) => self.state.known.retain(|d| d.id != id),
            Command::ClearReceived => self.state.received.clear(),
            Command::Try(what) => self.pretend(&what),
        }
        self.look_around();
    }

    fn at(&mut self, now: Duration) {
        self.now = now;
        self.looking_until = self.looking_until.filter(|end| *end > now);
        self.look_around();
        self.go_on();
    }

    fn next(&self) -> Option<Duration> {
        let silent = self.situation == Situation::Silent;
        let transfer = self.state.transfer.as_ref().and_then(|t| match t.stage {
            Stage::Pair | Stage::Ask if silent => Some(self.since + RUNS_OUT_AFTER),
            Stage::Pair if !self.other_confirmed => Some(self.since + ANSWERS_AFTER),
            Stage::Ask if t.sending => Some(self.since + ANSWERS_AFTER),
            Stage::Run => Some(self.now + Duration::from_millis(100)),
            _ => None,
        });
        self.looking_until.into_iter().chain(transfer).min()
    }
}

fn own_name(on: On) -> &'static str {
    if on == On::Computer { "Desk computer" } else { "Pocket phone" }
}

/// The made-up speed.
fn lasts(t: &Transfer) -> Duration {
    Duration::from_millis(3500 + (t.total() / 50_000).min(3500))
}

/// Four different symbols. The real ones come from the two devices' keys, never from a clock.
fn symbols(seed: u64) -> [u8; 4] {
    let mut left: Vec<u8> = (0..SYMBOLS.len() as u8).collect();
    let mut seed = seed / 1000;
    std::array::from_fn(|_| {
        let i = (seed % left.len() as u64) as usize;
        seed = seed / 8 + 5;
        left.remove(i)
    })
}
