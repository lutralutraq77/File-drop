//! One sending or receiving, from comparing symbols to how it ended.

use crate::art::SYMBOLS;
use crate::data::{Device, File, Situation};
use crate::part::Front;
use crate::part::{Button, Part, button, row};
use crate::{count, file_row, opens, size, total, what};
use std::time::Duration;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum State {
    /// Two devices that never met compare symbols.
    Pair,
    /// The receiver has to accept.
    Ask,
    /// Under way since then.
    Run(Duration),
    Done,
    Late,
    Declined,
    Stopped,
    Broke,
    Full,
    Different,
}

pub struct Transfer {
    pub sending: bool,
    /// The other device's id and name.
    pub with: String,
    pub name: String,
    pub files: Vec<File>,
    pub state: State,
    /// Where received files go. It stays the same once they were accepted.
    pub folder: String,
    symbols: [&'static str; 4],
    /// Who said that the symbols match: this device, the other one.
    matched: (bool, bool),
    /// When it started waiting for someone.
    since: Duration,
    /// How much is through, from 0 to 1.
    part: f64,
}

// DEMO: how long the made-up other device takes, and when a question runs out
const ANSWERS_AFTER: Duration = Duration::from_millis(1500);
const RUNS_OUT_AFTER: Duration = Duration::from_secs(7);

impl Transfer {
    pub fn new(sending: bool, with: &Device, files: Vec<File>, met: bool, now: Duration) -> Transfer {
        Transfer {
            sending,
            with: with.id.into(),
            name: with.name.clone(),
            files,
            state: if met { State::Ask } else { State::Pair },
            folder: String::new(),
            symbols: symbols(now.as_nanos() as u64),
            matched: (met, met),
            since: now,
            part: 0.0,
        }
    }

    pub fn live(&self) -> bool {
        matches!(self.state, State::Pair | State::Ask | State::Run(_))
    }

    /// Both sides said that the symbols match, now or an earlier time.
    pub fn met(&self) -> bool {
        self.matched == (true, true)
    }

    /// The device was removed. It counts as a new one from now on.
    pub fn forget(&mut self) {
        self.matched = (false, false);
    }

    /// DEMO: the made-up other device, and the made-up connection. Says whether something ended or was agreed.
    pub fn at(&mut self, now: Duration, situation: Situation) -> bool {
        let waited = now.saturating_sub(self.since);
        let answers = waited >= ANSWERS_AFTER && situation != Situation::Silent;
        let before = (self.state, self.met());
        if situation == Situation::Silent && waited >= RUNS_OUT_AFTER && matches!(self.state, State::Pair | State::Ask)
        {
            self.state = State::Late;
        }
        if self.state == State::Pair {
            self.matched.1 |= answers;
            if self.met() {
                self.state = State::Ask;
                self.since = now;
            }
        } else if self.state == State::Ask && self.sending && answers {
            self.run(now, situation);
        }
        if let State::Run(start) = self.state {
            self.part = (now.saturating_sub(start).as_secs_f64() / self.lasts().as_secs_f64()).min(1.0);
            if situation == Situation::Breaks && self.part > 0.55 {
                self.state = State::Broke;
            } else if self.part >= 1.0 {
                self.state = State::Done;
            }
        }
        before != (self.state, self.met())
    }

    fn run(&mut self, now: Duration, situation: Situation) {
        self.state = if situation == Situation::Full { State::Full } else { State::Run(now) };
    }

    /// DEMO: the made-up speed.
    fn lasts(&self) -> Duration {
        Duration::from_millis(3500 + (total(&self.files) / 50_000).min(3500))
    }

    /// When something can happen without a tap.
    pub fn next(&self, now: Duration, situation: Situation) -> Option<Duration> {
        let silent = situation == Situation::Silent;
        match self.state {
            State::Pair | State::Ask if silent => Some(self.since + RUNS_OUT_AFTER),
            State::Pair if !self.matched.1 => Some(self.since + ANSWERS_AFTER),
            State::Ask if self.sending => Some(self.since + ANSWERS_AFTER),
            State::Run(_) => Some(now + Duration::from_millis(100)),
            _ => None,
        }
    }

    pub fn answer(&mut self, act: &str, now: Duration, situation: Situation) {
        match (act, self.state) {
            ("match", State::Pair) => self.matched.0 = true,
            ("differ", State::Pair) => self.state = State::Different,
            ("yes", State::Ask) if !self.sending => self.run(now, situation),
            ("no", State::Ask) if !self.sending => self.state = State::Declined,
            ("stop", _) if self.live() => self.state = State::Stopped,
            _ => {}
        }
    }

    pub fn body(&self, folder: &str) -> Vec<Part> {
        let (name, out) = (&self.name, self.sending);
        let heading = |text: String| Part::Heading(text);
        let one = |b: Button| Part::Buttons(vec![b]);
        match self.state {
            State::Pair => {
                let mut parts = vec![heading("Same symbols on both screens?".into()), Part::Symbols(self.symbols)];
                if self.matched.0 {
                    parts.push(Part::Text(format!("Now confirm on {name}.")));
                    parts.push(one(button("Cancel", "stop")));
                } else {
                    parts.push(Part::Buttons(vec![
                        button("They don’t match", "differ"),
                        button("They match", "match").solid(true),
                    ]));
                }
                parts
            }
            State::Ask if out => {
                vec![heading(format!("Waiting for {name}")), self.list(), one(button("Cancel sending", "stop"))]
            }
            State::Ask => vec![
                heading(format!("{name} wants to send you {}", count(self.files.len()))),
                self.list(),
                Part::Text(format!("Saves to {folder}.")),
                Part::Buttons(vec![button("Decline", "no"), button("Accept", "yes").solid(true)]),
            ],
            State::Run(_) => {
                let all = total(&self.files);
                let through = size((all as f64 * self.part) as u64);
                vec![
                    heading(if out { format!("Sending to {name}") } else { format!("Getting files from {name}") }),
                    self.list(),
                    Part::Progress((self.part * 20.0) as u8, format!("{through} of {}", size(all))),
                    one(button(if out { "Stop sending" } else { "Stop receiving" }, "stop")),
                ]
            }
            State::Done if out => {
                vec![
                    heading(format!("Sent to {name}")),
                    Part::Text(what(&self.files)),
                    one(button("Done", "done").solid(true)),
                ]
            }
            State::Done => vec![
                heading(format!("Received from {name}")),
                Part::Text(format!("Saved to {}.", self.folder)),
                Part::List(self.files.iter().take(4).map(|f| opens(file_row(f))).collect()),
                one(button("Done", "done").solid(true)),
            ],
            _ => {
                let (title, why) = self.ending();
                let mut buttons = vec![button("Close", "done")];
                if out && self.state != State::Different {
                    buttons.push(button("Try again", "retry").solid(true));
                }
                vec![heading(title.into()), Part::Text(why.into()), Part::Buttons(buttons)]
            }
        }
    }

    /// What went wrong, and what to do about it.
    fn ending(&self) -> (&'static str, &'static str) {
        match (self.state, self.sending) {
            (State::Late, true) => ("No answer", "Nobody accepted in time."),
            (State::Late, false) => ("No answer", "You didn’t answer in time. Ask them to send it again."),
            (State::Declined, true) => ("They declined", "Nothing was sent."),
            (State::Declined, false) => ("You declined", "Nothing was saved."),
            (State::Broke, true) => {
                ("It didn’t arrive", "The connection broke. Move closer to the router and try again.")
            }
            (State::Broke, false) => ("It didn’t arrive", "The connection broke. Ask them to send it again."),
            (State::Full, true) => {
                ("It didn’t arrive", "The other device is full. Free some space there and try again.")
            }
            (State::Full, false) => {
                ("It didn’t arrive", "This device is full. Free some space and ask them to send it again.")
            }
            (State::Different, _) => {
                ("Not connected", "The symbols were different, so this may be a stranger’s device. Nothing was sent.")
            }
            _ => ("Stopped", "No files were saved."),
        }
    }

    /// The first three files, and how many more there are.
    fn list(&self) -> Part {
        let mut rows: Vec<_> = self.files.iter().take(3).map(file_row).collect();
        if self.files.len() > 3 {
            rows.push(row(Front::None, format!("and {} more", self.files.len() - 3)));
        }
        Part::List(rows)
    }
}

/// DEMO: four different symbols. The real ones come from the two devices' keys, never from a clock.
fn symbols(seed: u64) -> [&'static str; 4] {
    let mut left = SYMBOLS.to_vec();
    let mut seed = seed / 1000;
    std::array::from_fn(|_| {
        let i = (seed % left.len() as u64) as usize;
        seed = seed / 8 + 5;
        left.remove(i)
    })
}
