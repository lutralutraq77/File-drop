//! A [`State`] or a [`Command`] as one line of text: words with tabs between them.
//!
//! What can't be read gives `None`, never half a state.

use crate::*;

struct Out(String);

impl Out {
    fn word(&mut self, word: &str) -> &mut Out {
        if !self.0.is_empty() {
            self.0.push('\t');
        }
        for c in word.chars() {
            match c {
                '\\' => self.0.push_str("\\\\"),
                '\t' => self.0.push_str("\\t"),
                '\n' => self.0.push_str("\\n"),
                '\r' => self.0.push_str("\\r"),
                c => self.0.push(c),
            }
        }
        self
    }

    fn number(&mut self, n: impl ToString) -> &mut Out {
        self.word(&n.to_string())
    }

    fn yes(&mut self, yes: bool) -> &mut Out {
        self.word(if yes { "yes" } else { "no" })
    }

    fn all<T>(&mut self, all: &[T], one: impl Fn(&mut Out, &T)) -> &mut Out {
        self.number(all.len());
        all.iter().for_each(|t| one(self, t));
        self
    }
}

struct In<'a>(std::str::Split<'a, char>);

impl In<'_> {
    fn word(&mut self) -> Option<String> {
        let mut out = String::new();
        let mut letters = self.0.next()?.chars();
        while let Some(c) = letters.next() {
            out.push(match c {
                '\\' => match letters.next()? {
                    '\\' => '\\',
                    't' => '\t',
                    'n' => '\n',
                    'r' => '\r',
                    _ => return None,
                },
                c => c,
            });
        }
        Some(out)
    }

    fn number<T: std::str::FromStr>(&mut self) -> Option<T> {
        self.word()?.parse().ok()
    }

    fn yes(&mut self) -> Option<bool> {
        self.one_of([("yes", true), ("no", false)])
    }

    fn one_of<T, const N: usize>(&mut self, names: [(&str, T); N]) -> Option<T> {
        let word = self.word()?;
        names.into_iter().find(|(name, _)| *name == word).map(|(_, value)| value)
    }

    fn all<T>(&mut self, one: impl Fn(&mut Self) -> Option<T>) -> Option<Vec<T>> {
        // No room is made for the number beforehand: it may be wrong.
        (0..self.number::<usize>()?).map(|_| one(self)).collect()
    }

    /// The value, if nothing comes after it.
    fn end<T>(mut self, value: T) -> Option<T> {
        self.0.next().is_none().then_some(value)
    }
}

/// The words for the values of an enum, for both ways.
macro_rules! names {
    ($kind:ident, $write:ident, $read:ident, $($value:ident $word:literal)*) => {
        fn $write(value: $kind) -> &'static str {
            match value { $($kind::$value => $word),* }
        }
        fn $read(from: &mut In) -> Option<$kind> {
            from.one_of([$(($word, $kind::$value)),*])
        }
    };
}

names!(Network, network, read_network, None "none" Home "home" Tailscale "tailscale" OtherVpn "vpn");
names!(Looking, looking, read_looking, No "no" First "first" Again "again");
names!(Kind, kind, read_kind, Computer "computer" Laptop "laptop" Phone "phone" Tablet "tablet");
names!(Stage, stage, read_stage, Pair "pair" Ask "ask" Run "run" Done "done" Late "late" Declined "declined"
    Stopped "stopped" Broke "broke" Full "full" Different "different");

fn device(to: &mut Out, d: &Device) {
    to.word(&d.id).word(&d.name).word(kind(d.kind));
}

fn read_device(from: &mut In) -> Option<Device> {
    Some(Device { id: from.word()?, name: from.word()?, kind: read_kind(from)? })
}

fn file(to: &mut Out, f: &File) {
    to.word(&f.name).number(f.bytes).word(&f.hue.map_or("-".into(), |h| h.to_string()));
}

fn read_file(from: &mut In) -> Option<File> {
    let (name, bytes, hue) = (from.word()?, from.number()?, from.word()?);
    Some(File { name, bytes, hue: if hue == "-" { None } else { Some(hue.parse().ok()?) } })
}

fn transfer(to: &mut Out, t: &Transfer) {
    device(to.yes(t.sending), &t.with);
    to.all(&t.files, file).word(stage(t.stage));
    t.symbols.iter().for_each(|s| _ = to.number(s));
    to.yes(t.confirmed).number(t.through).word(&t.folder);
}

fn read_transfer(from: &mut In) -> Option<Transfer> {
    let (sending, with, files, stage) = (from.yes()?, read_device(from)?, from.all(read_file)?, read_stage(from)?);
    let mut symbols = [0; 4];
    for s in &mut symbols {
        *s = from.number().filter(|n| usize::from(*n) < SYMBOLS.len())?;
    }
    let (confirmed, through, folder) = (from.yes()?, from.number()?, from.word()?);
    Some(Transfer { sending, with, files, stage, symbols, confirmed, through, folder })
}

pub fn state(s: &State) -> String {
    let mut to = Out(String::new());
    to.word("state").word(&s.name).yes(s.receiving).word(&s.folder).word(&s.downloads);
    to.word(network(s.network)).word(looking(s.looking));
    to.all(&s.devices, device).all(&s.known, device);
    to.all(&s.received, |to, got| {
        file(to, &got.file);
        to.word(&got.from);
    });
    to.all(s.transfer.as_slice(), transfer).all(s.situation.as_slice(), |to, s| _ = to.word(s));
    to.0
}

pub fn read_state(line: &str) -> Option<State> {
    let mut from = In(line.split('\t'));
    if from.word()? != "state" {
        return None;
    }
    let state = State {
        name: from.word()?,
        receiving: from.yes()?,
        folder: from.word()?,
        downloads: from.word()?,
        network: read_network(&mut from)?,
        looking: read_looking(&mut from)?,
        devices: from.all(read_device)?,
        known: from.all(read_device)?,
        received: from.all(|from| Some(Got { file: read_file(from)?, from: from.word()? }))?,
        transfer: from.all(read_transfer)?.pop(),
        situation: from.all(In::word)?.pop(),
    };
    from.end(state)
}

pub fn command(c: &Command) -> String {
    let mut to = Out(String::new());
    match c {
        Command::LookAgain => to.word("look"),
        Command::Send(id, files) => to.word("send").word(id).all(files, file),
        Command::Match(yes) => to.word("match").yes(*yes),
        Command::Accept(yes) => to.word("accept").yes(*yes),
        Command::Stop => to.word("stop"),
        Command::Close => to.word("close"),
        Command::Name(name) => to.word("name").word(name),
        Command::Receive(on) => to.word("receive").yes(*on),
        Command::Folder(folder) => to.word("folder").word(folder),
        Command::Remove(id) => to.word("remove").word(id),
        Command::ClearReceived => to.word("clear"),
        Command::Try(what) => to.word("try").word(what),
    };
    to.0
}

pub fn read_command(line: &str) -> Option<Command> {
    let mut from = In(line.split('\t'));
    let command = match &*from.word()? {
        "look" => Command::LookAgain,
        "send" => Command::Send(from.word()?, from.all(read_file)?),
        "match" => Command::Match(from.yes()?),
        "accept" => Command::Accept(from.yes()?),
        "stop" => Command::Stop,
        "close" => Command::Close,
        "name" => Command::Name(from.word()?),
        "receive" => Command::Receive(from.yes()?),
        "folder" => Command::Folder(from.word()?),
        "remove" => Command::Remove(from.word()?),
        "clear" => Command::ClearReceived,
        "try" => Command::Try(from.word()?),
        _ => return None,
    };
    from.end(command)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn device(id: &str) -> Device {
        Device { id: id.into(), name: format!("{id}'s\tname\n"), kind: Kind::Tablet }
    }

    fn file() -> File {
        File { name: "a\\t b\r.txt".into(), bytes: u64::MAX, hue: None }
    }

    fn full() -> State {
        let transfer = Transfer {
            sending: true,
            with: device("x"),
            files: vec![file(), File { hue: Some(350), ..file() }],
            stage: Stage::Run,
            symbols: [7, 0, 3, 1],
            confirmed: true,
            through: 12,
            folder: String::new(),
        };
        State {
            name: "É \\ é".into(),
            receiving: false,
            folder: "~/a".into(),
            downloads: "~/Downloads".into(),
            network: Network::OtherVpn,
            looking: Looking::Again,
            devices: vec![device("a"), device("b")],
            known: vec![device("c")],
            received: vec![Got { file: file(), from: "".into() }],
            transfer: Some(transfer),
            situation: Some("Home".into()),
        }
    }

    #[test]
    fn a_state_comes_back_the_same() {
        let line = state(&full());
        assert!(!line.contains(['\n', '\r']), "it is one line: {line}");
        assert_eq!(read_state(&line), Some(full()));
        let bare =
            State { transfer: None, situation: None, devices: vec![], known: vec![], received: vec![], ..full() };
        assert_eq!(read_state(&state(&bare)), Some(bare));
    }

    #[test]
    fn every_word_of_an_enum_comes_back_the_same() {
        for network in [Network::None, Network::Home, Network::Tailscale, Network::OtherVpn] {
            for looking in [Looking::No, Looking::First, Looking::Again] {
                let s = State { network, looking, ..full() };
                assert_eq!(read_state(&state(&s)), Some(s));
            }
        }
        for kind in [Kind::Computer, Kind::Laptop, Kind::Phone, Kind::Tablet] {
            let s = State { known: vec![Device { kind, ..device("k") }], ..full() };
            assert_eq!(read_state(&state(&s)), Some(s));
        }
        use Stage::*;
        for stage in [Pair, Ask, Run, Done, Late, Declined, Stopped, Broke, Full, Different] {
            let transfer = Some(Transfer { stage, ..full().transfer.unwrap() });
            let s = State { transfer, ..full() };
            assert_eq!(read_state(&state(&s)), Some(s));
        }
    }

    #[test]
    fn a_line_that_is_cut_off_or_too_long_is_not_a_state() {
        let line = state(&full());
        let words: Vec<&str> = line.split('\t').collect();
        for n in 0..words.len() {
            assert_eq!(read_state(&words[..n].join("\t")), None, "{n} words");
        }
        assert_eq!(read_state(&(line.clone() + "\tmore")), None);
        assert_eq!(read_state(&line.replace("7\t0\t3\t1", "8\t0\t3\t1")), None, "there are eight symbols, from 0");
        assert_eq!(read_state(&line.replacen("state", "stat", 1)), None);
        assert_eq!(read_state("state\tbad \\x end"), None);
    }

    #[test]
    fn commands_come_back_the_same() {
        let all = [
            Command::LookAgain,
            Command::Send("a\tb".into(), vec![file(), file()]),
            Command::Match(true),
            Command::Match(false),
            Command::Accept(true),
            Command::Accept(false),
            Command::Stop,
            Command::Close,
            Command::Name(String::new()),
            Command::Receive(false),
            Command::Folder("/media/usb stick".into()),
            Command::Remove("x".into()),
            Command::ClearReceived,
            Command::Try("again".into()),
        ];
        for c in all {
            assert_eq!(read_command(&command(&c)), Some(c));
        }
        for bad in [
            "",
            "nonsense",
            "stop\tnow",
            "match",
            "match\tmaybe",
            "send\tx\t99999999999999999\ta",
            "send\tx\t2\ta\t1\t-",
        ] {
            assert_eq!(read_command(bad), None, "{bad}");
        }
    }

    #[test]
    fn only_a_transfer_under_way_is_live() {
        use Stage::*;
        let live = |stage| Transfer { stage, ..full().transfer.unwrap() }.live();
        assert!([Pair, Ask, Run].into_iter().all(live));
        assert!(![Done, Late, Declined, Stopped, Broke, Full, Different].into_iter().any(live));
        let files = [File { bytes: 2, ..file() }, File { bytes: 3, ..file() }];
        assert_eq!(total(&files), 5);
    }
}
