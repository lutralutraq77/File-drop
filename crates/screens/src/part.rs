//! What a screen is made of. The computer's window and the phone each draw these in their own way.

use crate::art::{Art, icon, picture};

/// A piece of text. File sizes stand in a typewriter font.
#[derive(Clone, Debug, PartialEq)]
pub struct Words {
    pub text: String,
    pub mono: bool,
}

pub fn plain(text: impl Into<String>) -> Words {
    Words { text: text.into(), mono: false }
}

pub fn mono(text: impl Into<String>) -> Words {
    Words { text: text.into(), mono: true }
}

/// `act` is what [`crate::App::tap`] gets when it is tapped.
#[derive(Clone, Debug, PartialEq)]
pub struct Button {
    pub label: String,
    pub act: String,
    /// The main action, or the chosen one of a few.
    pub solid: bool,
    pub enabled: bool,
}

pub fn button(label: impl Into<String>, act: impl Into<String>) -> Button {
    Button { label: label.into(), act: act.into(), solid: false, enabled: true }
}

impl Button {
    pub fn solid(self, solid: bool) -> Button {
        Button { solid, ..self }
    }

    /// Solid and usable, or off.
    pub fn when(self, enabled: bool) -> Button {
        Button { solid: enabled, enabled, ..self }
    }
}

/// What stands in front of a row.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Front {
    None,
    Icon(&'static str),
    /// A small square with a document in it, or with a picture.
    File(Option<u16>),
}

impl Front {
    pub fn boxed(self) -> bool {
        matches!(self, Front::File(_))
    }

    pub fn art(self) -> Option<Art> {
        match self {
            Front::None => None,
            Front::Icon(name) => Some(icon(name)),
            Front::File(None) => Some(icon("doc")),
            Front::File(Some(hue)) => Some(picture(hue)),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    pub front: Front,
    pub title: String,
    pub note: Vec<Words>,
    /// A word at the end, such as "Open".
    pub end: String,
    /// The whole row can be tapped.
    pub act: Option<String>,
    pub chosen: bool,
    pub button: Option<Button>,
}

pub fn row(front: Front, title: impl Into<String>) -> Row {
    Row { front, title: title.into(), note: vec![], end: String::new(), act: None, chosen: false, button: None }
}

/// A device to send to.
#[derive(Clone, Debug, PartialEq)]
pub struct Card {
    pub icon: &'static str,
    pub name: String,
    pub note: String,
    pub act: String,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Part {
    Heading(String),
    /// The name of a setting.
    Label(String),
    Text(String),
    Dim(String),
    /// Says what is wrong. Read out at once to people who don't see it.
    Problem(String),
    Cards(Vec<Card>),
    List(Vec<Row>),
    Buttons(Vec<Button>),
    /// Joined buttons, one of them chosen.
    Choice(Vec<Button>),
    /// `id` is what [`crate::App::typed`] gets, `label` is for people who don't see the screen.
    Field {
        id: &'static str,
        label: String,
        value: String,
        button: Option<Button>,
    },
    Symbols([&'static str; 4]),
    /// How many of the 20 blocks are full, and the same in words.
    Progress(u8, String),
    /// What belongs to one setting, closer together.
    Group(Vec<Part>),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Dialog {
    pub title: String,
    pub body: Vec<Part>,
    /// The first one leaves the dialog, and has the focus.
    pub buttons: Vec<Button>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Screen {
    pub tabs: Vec<Button>,
    /// Everything stays in a narrow column, also in a wide window.
    pub narrow: bool,
    pub body: Vec<Part>,
    pub foot: Option<(Vec<Words>, Vec<Button>)>,
    pub dialog: Option<Dialog>,
}

impl Screen {
    /// How far a file is, if one is under way.
    pub fn progress(&self) -> Option<(u8, &str)> {
        self.body
            .iter()
            .find_map(|p| if let Part::Progress(full, amount) = p { Some((*full, &**amount)) } else { None })
    }

    /// The screen without what changes all the time while a file is under way.
    pub fn resting(&self) -> Screen {
        let mut screen = self.clone();
        for part in &mut screen.body {
            if let Part::Progress(full, amount) = part {
                *full = 0;
                amount.clear();
            }
        }
        screen
    }
}
