//! What File-drop shows and what each tap does, for the computer and the phone alike.
//!
//! [`App::screen`] describes the screen as a list of parts. Whoever draws them hands back what was tapped or typed.
//! Nothing here runs by itself: [`App::next`] says when the screen can change without a tap.

pub mod art;
pub mod data;
pub mod part;
mod transfer;
pub mod wire;

use data::{File, Got, On, Situation};
use part::{Button, Card, Dialog, Front, Part, Row, Screen, Words, button, mono, plain, row};
use std::time::Duration;
use transfer::{State, Transfer};

#[derive(Clone, Copy, PartialEq)]
enum Page {
    Send,
    Received,
    Settings,
}

enum Open {
    /// Choosing files, and for whom if a device was tapped first.
    Files {
        to: Option<String>,
        chosen: Vec<String>,
    },
    /// Choosing the folder to save in: where it looks, the new folder's name, and what is wrong with that.
    Folder {
        at: String,
        new: String,
        problem: &'static str,
    },
    Remove(String),
    File(String),
}

pub struct App {
    on: On,
    /// The time since the app started.
    now: Duration,
    page: Page,
    open: Option<Open>,
    name: String,
    receiving: bool,
    folder: String,
    /// A folder that was typed but isn't there.
    missing: Option<String>,
    folders: Vec<String>,
    /// The devices that were met before.
    met: Vec<String>,
    picked: Vec<File>,
    received: Vec<Got>,
    transfer: Option<Transfer>,
    situation: Situation,
    looking_until: Option<Duration>,
    /// The field someone is typing in, and what is in it so far.
    draft: Option<(String, String)>,
}

/// How long looking takes. DEMO: the made-up time.
const LOOKING: Duration = Duration::from_millis(1500);

impl App {
    pub fn new(on: On) -> App {
        let folders = data::folders(on);
        App {
            on,
            now: Duration::ZERO,
            page: Page::Send,
            open: None,
            name: own_name(on).into(),
            receiving: true,
            folder: folders[0].clone(),
            missing: None,
            folders,
            met: vec!["laptop".into()],
            picked: vec![],
            received: data::received(on),
            transfer: None,
            situation: Situation::Home,
            looking_until: None,
            draft: None,
        }
    }

    /// Lets time pass. `now` is the time since the app started.
    pub fn at(&mut self, now: Duration) {
        self.now = now;
        self.looking_until = self.looking_until.filter(|end| *end > now);
        if let Some(t) = &mut self.transfer
            && t.at(now, self.situation)
        {
            match t.state {
                State::Done if t.sending => self.picked.clear(),
                State::Done => {
                    let new = t.files.iter().map(|f| Got { file: f.clone(), from: t.name.clone() });
                    self.received.splice(0..0, new);
                }
                _ => {}
            }
            if t.met() && !self.met.contains(&t.with) {
                self.met.push(t.with.clone());
            }
        }
    }

    /// When the screen can change by itself, if at all. Until then there is nothing to do.
    pub fn next(&self) -> Option<Duration> {
        let transfer = self.transfer.as_ref().and_then(|t| t.next(self.now, self.situation));
        self.looking_until.into_iter().chain(transfer).min()
    }

    /// What is in a field so far. It counts after [`App::enter`] or the next tap.
    pub fn typing(&mut self, id: &str, text: &str) {
        self.draft = Some((id.into(), text.into()));
    }

    /// Takes over what was typed.
    pub fn enter(&mut self) {
        let Some((id, text)) = self.draft.take() else { return };
        let text = text.trim();
        match &*id {
            "name" => {
                self.name = if text.is_empty() { own_name(self.on).into() } else { text.chars().take(24).collect() }
            }
            "folder" => {
                let path = if text.len() > 1 { text.trim_end_matches('/') } else { text };
                self.missing = None;
                if path.is_empty() {
                    self.folder = self.folders[0].clone();
                } else if self.folders.iter().any(|f| f == path) {
                    self.folder = path.into();
                } else {
                    self.missing = Some(path.into());
                }
            }
            "new-folder" => {
                if let Some(Open::Folder { new, .. }) = &mut self.open {
                    *new = text.into();
                }
            }
            _ => {}
        }
    }

    /// What is in a field: what is being typed there, or else `value`.
    fn draft(&self, id: &str, value: &str) -> String {
        self.draft.as_ref().filter(|(field, _)| field == id).map_or(value, |(_, text)| text).into()
    }

    /// Files were dragged onto a device. They are sent at once.
    pub fn dropped(&mut self, to: &str, files: Vec<File>) {
        if !files.is_empty() && self.transfer.is_none() {
            self.picked = files;
            self.send(to);
        }
    }

    /// Does what a button says. `act` comes from the [`Screen`].
    pub fn tap(&mut self, act: &str) {
        self.enter();
        let (what, which) = act.split_once(':').unwrap_or((act, ""));
        match what {
            "page" => {
                self.page = match which {
                    "received" => Page::Received,
                    "settings" => Page::Settings,
                    _ => Page::Send,
                }
            }
            "to" if self.picked.is_empty() => self.open = Some(Open::Files { to: Some(which.into()), chosen: vec![] }),
            "to" => self.send(which),
            "choose" => {
                let chosen = self.picked.iter().map(|f| f.name.clone()).collect();
                self.open = Some(Open::Files { to: None, chosen });
            }
            "unpick" => self.picked.clear(),
            "look" => self.looking_until = Some(self.now + LOOKING),
            "network" => self.situation = Situation::Home, // DEMO: as if it was turned on in the settings
            "file" => {
                if let Some(Open::Files { chosen, .. }) = &mut self.open {
                    match chosen.iter().position(|c| c == which) {
                        Some(i) => drop(chosen.remove(i)),
                        None => chosen.push(which.into()),
                    }
                }
            }
            "picked" => {
                if let Some(Open::Files { to, chosen }) = self.open.take() {
                    self.picked = self.files().into_iter().filter(|f| chosen.contains(&f.name)).collect();
                    if let Some(to) = to {
                        self.send(&to);
                    }
                }
            }
            "leave" => self.open = None,
            "match" | "differ" | "yes" | "no" | "stop" => {
                if let Some(t) = &mut self.transfer {
                    if what == "yes" {
                        t.folder.clone_from(&self.folder);
                    }
                    t.answer(what, self.now, self.situation);
                }
                self.at(self.now);
            }
            "done" => self.transfer = None,
            "retry" => {
                if let Some(t) = self.transfer.take() {
                    self.picked = t.files;
                    self.send(&t.with);
                }
            }
            "open" => self.open = Some(Open::File(which.into())),
            "clear" => self.received.clear(),
            "receive" => self.receiving = which == "on",
            "folder" => {
                self.missing = None;
                let at = if self.folders.contains(&self.folder) { self.folder.clone() } else { self.root().into() };
                self.open = Some(Open::Folder { at, new: String::new(), problem: "" });
            }
            "downloads" => {
                self.missing = None;
                self.folder = self.folders[0].clone();
            }
            "into" => self.open = Some(Open::Folder { at: which.into(), new: String::new(), problem: "" }),
            "up" => {
                if let Some(Open::Folder { at, .. }) = &self.open {
                    let above = at.rsplit_once('/').map_or("", |(above, _)| above);
                    let at = if self.folders.iter().any(|f| f == above) { above } else { self.root() }.to_string();
                    self.open = Some(Open::Folder { at, new: String::new(), problem: "" });
                }
            }
            "create" => self.create(),
            "use" => {
                if let Some(Open::Folder { at, .. }) = self.open.take() {
                    self.missing = None;
                    self.folder = at;
                }
            }
            "remove" => self.open = Some(Open::Remove(which.into())),
            "forget" => {
                self.met.retain(|d| d != which);
                if let Some(t) = self.transfer.as_mut().filter(|t| t.with == which) {
                    t.forget();
                }
                self.open = None;
            }
            "try" => self.pretend(which),
            _ => {}
        }
    }

    /// DEMO: switches the made-up world to another situation, lets a device send something, or starts again.
    fn pretend(&mut self, which: &str) {
        match which {
            "again" => {
                let now = self.now;
                *self = App::new(self.on);
                self.now = now;
            }
            "get" => {
                let device = &data::devices(self.on, Situation::Home)[0];
                let met = self.met.iter().any(|d| d == device.id);
                self.transfer = Some(Transfer::new(false, device, data::incoming(self.on), met, self.now));
                self.page = Page::Send;
            }
            _ => {
                if let Some((s, _)) = Situation::ALL.iter().find(|(s, _)| format!("{s:?}") == which) {
                    self.situation = *s;
                    self.transfer = None;
                    self.page = Page::Send;
                }
            }
        }
    }

    /// The files to choose from, with those first that were dragged here from somewhere else.
    fn files(&self) -> Vec<File> {
        let known = data::files(self.on);
        let dragged = self.picked.iter().filter(|p| !known.contains(p)).cloned();
        dragged.chain(known.iter().cloned()).collect()
    }

    fn send(&mut self, to: &str) {
        let device = data::devices(self.on, self.situation).into_iter().find(|d| d.id == to);
        if let Some(device) = device.filter(|_| !self.picked.is_empty()) {
            let met = self.met.iter().any(|d| d == to);
            self.transfer = Some(Transfer::new(true, &device, self.picked.clone(), met, self.now));
            self.page = Page::Send;
        }
    }

    fn create(&mut self) {
        let Some(Open::Folder { at, new, problem }) = &mut self.open else { return };
        let path = if at.is_empty() { new.clone() } else { format!("{at}/{new}") };
        *problem = if new.is_empty() {
            "Type a name first."
        } else if new.contains('/') || new.chars().all(|c| c == '.') {
            "Use a name without a /."
        } else if self.folders.contains(&path) {
            "That folder already exists."
        } else {
            ""
        };
        if problem.is_empty() {
            self.folders.push(path.clone());
            self.open = Some(Open::Folder { at: path, new: String::new(), problem: "" });
        }
    }

    /// Where choosing a folder starts. On the phone that is the storage itself, which can't be chosen.
    fn root(&self) -> &'static str {
        if self.on == On::Computer { "~" } else { "" }
    }

    pub fn screen(&self) -> Screen {
        let busy = self.transfer.as_ref().is_some_and(Transfer::live) && self.page != Page::Send;
        let tab = |label: &str, act: &str, page| button(label, act).solid(self.page == page);
        Screen {
            tabs: vec![
                tab(if busy { "Send (busy)" } else { "Send" }, "page:send", Page::Send),
                tab("Received", "page:received", Page::Received),
                tab("Settings", "page:settings", Page::Settings),
            ],
            narrow: self.page == Page::Settings || self.page == Page::Send && self.transfer.is_some(),
            body: match (self.page, &self.transfer) {
                (Page::Send, Some(t)) => t.body(&self.folder),
                (Page::Send, None) => self.devices(),
                (Page::Received, _) => self.list(),
                (Page::Settings, _) => self.settings(),
            },
            foot: self.foot(),
            dialog: self.open.as_ref().map(|open| self.dialog(open)),
        }
    }

    fn devices(&self) -> Vec<Part> {
        let mut parts = vec![];
        if !self.receiving {
            let mut off = row(Front::None, "Receiving is off");
            off.note = vec![plain("Nobody can send to you.")];
            off.button = Some(button("Turn on", "receive:on"));
            parts.push(Part::List(vec![off]));
        }
        let looking = self.situation == Situation::Looking || self.looking_until.is_some();
        let found = data::devices(self.on, self.situation);
        let say = |heading: &str, text: &str, b: Button| {
            vec![Part::Heading(heading.into()), Part::Text(text.into()), Part::Buttons(vec![b.solid(true)])]
        };
        parts.extend(match self.situation {
            Situation::Offline => {
                say("No network", "Connect to Wi-Fi, a cable or Tailscale.", button("Open network settings", "network"))
            }
            _ if looking => vec![Part::Heading("Looking for devices".into())],
            Situation::Vpn => say(
                "A VPN is on",
                "It hides this device. Turn it off, or use Tailscale on both devices.",
                button("Look again", "look"),
            ),
            _ if found.is_empty() => say(
                "No device found",
                "Use the same network, and turn on receiving on the other device.",
                button("Look again", "look"),
            ),
            _ => {
                let card = |d: data::Device| Card {
                    icon: d.icon,
                    name: d.name,
                    note: if self.met.iter().any(|m| m == d.id) { "Yours" } else { "New" }.into(),
                    act: format!("to:{}", d.id),
                };
                let heading = if self.picked.is_empty() { "Pick a device" } else { "Send to" };
                vec![Part::Heading(heading.into()), Part::Cards(found.into_iter().map(card).collect())]
            }
        });
        if self.situation == Situation::Tailscale && !looking {
            parts.push(Part::Dim("Hidden on your home network.".into()));
        }
        parts
    }

    fn foot(&self) -> Option<(Vec<Words>, Vec<Button>)> {
        let quiet = matches!(self.situation, Situation::Offline | Situation::Looking);
        if self.page != Page::Send || self.transfer.is_some() || quiet {
            return None;
        }
        if self.picked.is_empty() {
            return Some((vec![], vec![button("Choose files", "choose")]));
        }
        let about = vec![plain(what(&self.picked)), mono(size(total(&self.picked)))];
        Some((about, vec![button("Change", "choose"), button("Clear", "unpick")]))
    }

    fn list(&self) -> Vec<Part> {
        if self.received.is_empty() {
            return vec![Part::Heading("Nothing received yet".into())];
        }
        let rows = self.received.iter().map(|got| {
            let mut r = file_row(&got.file);
            r.note.push(plain(format!(" from {}", got.from)));
            opens(r)
        });
        vec![
            Part::Heading("Received files".into()),
            Part::List(rows.collect()),
            Part::Buttons(vec![button("Clear list", "clear")]),
        ]
    }

    fn settings(&self) -> Vec<Part> {
        let phone = self.on == On::Phone;
        let name = Part::Field {
            id: "name",
            label: "Device name".into(),
            value: self.draft("name", &self.name),
            button: None,
        };

        let on_off =
            vec![button("On", "receive:on").solid(self.receiving), button("Off", "receive:off").solid(!self.receiving)];
        let also = if phone {
            "Also when File-drop is closed or the phone is locked."
        } else {
            "Also when File-drop is closed."
        };

        let mut folder = vec![Part::Label("Save files to".into())];
        if phone {
            folder.push(Part::List(vec![row(Front::Icon("folder"), &self.folder)]));
        } else {
            let value = self.draft("folder", self.missing.as_ref().unwrap_or(&self.folder));
            folder = vec![Part::Field { id: "folder", label: "Save files to".into(), value, button: None }];
        }
        if let Some(missing) = &self.missing {
            folder.push(Part::Problem(format!("There is no folder {missing}. Still saving to {}.", self.folder)));
        }
        let mut change = vec![button("Choose folder", "folder")];
        if self.folder != self.folders[0] || self.missing.is_some() {
            change.push(button("Use Downloads", "downloads"));
        }
        folder.push(Part::Buttons(change));

        let mine = data::devices(self.on, Situation::Home).into_iter().filter(|d| self.met.iter().any(|m| m == d.id));
        let mine: Vec<Row> = mine
            .map(|d| {
                let mut r = row(Front::Icon(d.icon), d.name);
                r.button = Some(button("Remove", format!("remove:{}", d.id)));
                r
            })
            .collect();
        let mine = if mine.is_empty() { Part::Dim("None yet".into()) } else { Part::List(mine) };

        // DEMO: only here to try the made-up situations
        let tries = Situation::ALL.iter().map(|(s, label)| {
            let mut r = row(Front::None, *label);
            r.act = Some(format!("try:{s:?}"));
            r.chosen = *s == self.situation;
            r
        });
        vec![
            Part::Group(vec![name]),
            Part::Group(vec![Part::Label("Receive files".into()), Part::Choice(on_off), Part::Dim(also.into())]),
            Part::Group(folder),
            Part::Group(vec![Part::Label("Your devices".into()), mine]),
            Part::Group(vec![
                Part::Label("Try a situation (made up)".into()),
                Part::List(tries.collect()),
                Part::Buttons(vec![button("Get files", "try:get"), button("Start again", "try:again")]),
            ]),
        ]
    }

    fn dialog(&self, open: &Open) -> Dialog {
        let cancel = || button("Cancel", "leave");
        match open {
            Open::Files { chosen, .. } => {
                let rows = self.files().into_iter().map(|f| {
                    let mut r = file_row(&f);
                    r.chosen = chosen.contains(&f.name);
                    r.end = if r.chosen { "Chosen" } else { "" }.into();
                    r.act = Some(format!("file:{}", f.name));
                    r
                });
                let label =
                    if chosen.is_empty() { "Choose files".into() } else { format!("Choose {}", count(chosen.len())) };
                Dialog {
                    title: "Choose files".into(),
                    body: vec![Part::List(rows.collect())],
                    buttons: vec![cancel(), button(label, "picked").when(!chosen.is_empty())],
                }
            }
            Open::Folder { at, new, problem } => {
                let mut rows = vec![];
                if at != self.root() {
                    let mut up = row(Front::Icon("back"), "Up one folder");
                    up.act = Some("up".into());
                    rows.push(up);
                }
                let mut inside: Vec<&String> = self.folders.iter().filter(|f| above(f) == at).collect();
                inside.sort();
                rows.extend(inside.into_iter().map(|f| {
                    let mut r = row(Front::Icon("folder"), f.rsplit('/').next().unwrap_or(f));
                    r.act = Some(format!("into:{f}"));
                    r
                }));
                if at != self.root() && rows.len() == 1 {
                    rows.push(row(Front::None, "No folders"));
                }
                let mut naming = vec![Part::Field {
                    id: "new-folder",
                    label: "New folder".into(),
                    value: self.draft("new-folder", new),
                    button: Some(button("Create", "create")),
                }];
                if !problem.is_empty() {
                    naming.push(Part::Problem(problem.to_string()));
                }
                let here = if at.is_empty() { "Phone storage" } else { at };
                Dialog {
                    title: "Choose a folder".into(),
                    body: vec![Part::Text(here.into()), Part::List(rows), Part::Group(naming)],
                    buttons: vec![cancel(), button("Use this folder", "use").when(!at.is_empty())],
                }
            }
            Open::Remove(id) => {
                let devices = data::devices(self.on, Situation::Home);
                let name = devices.iter().find(|d| d.id == id).map_or("this device", |d| &d.name);
                Dialog {
                    title: format!("Remove {name}?"),
                    body: vec![Part::Text("You compare symbols again next time.".into())],
                    buttons: vec![cancel(), button(format!("Remove {name}"), format!("forget:{id}")).solid(true)],
                }
            }
            // DEMO: the real file opens in the usual app for it
            Open::File(name) => Dialog {
                title: name.clone(),
                body: vec![Part::Text("This file is made up.".into())],
                buttons: vec![button("Close", "leave")],
            },
        }
    }
}

fn own_name(on: On) -> &'static str {
    if on == On::Computer { "Desk computer" } else { "Pocket phone" }
}

/// The folder that this one is in.
fn above(folder: &str) -> &str {
    folder.rsplit_once('/').map_or("", |(above, _)| above)
}

fn total(files: &[File]) -> u64 {
    files.iter().map(|f| f.bytes).sum()
}

/// A size in words, such as "4.2 MB".
fn size(bytes: u64) -> String {
    let megabytes = bytes as f64 / 1e6;
    match megabytes {
        m if m < 1.0 => format!("{:.0} KB", bytes as f64 / 1e3),
        m if m < 10.0 => format!("{m:.1} MB"),
        m if m < 1000.0 => format!("{m:.0} MB"),
        m => format!("{:.1} GB", m / 1e3),
    }
}

fn count(files: usize) -> String {
    if files == 1 { "1 file".into() } else { format!("{files} files") }
}

/// One file by its name, more by how many there are.
fn what(files: &[File]) -> String {
    if let [one] = files { one.name.clone() } else { count(files.len()) }
}

fn file_row(file: &File) -> Row {
    let mut r = row(Front::File(file.hue), &file.name);
    r.note = vec![mono(size(file.bytes))];
    r
}

/// The row of a file that arrived. Tapping it opens the file.
fn opens(mut r: Row) -> Row {
    r.act = Some(format!("open:{}", r.title));
    r.end = "Open".into();
    r
}

#[cfg(test)]
mod tests;
