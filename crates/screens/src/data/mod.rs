//! Where devices, files and folders come from. For now everything is made up.

mod made_up;

pub use made_up::{Situation, devices, files, folders, incoming, received};

/// Which kind of device File-drop runs on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum On {
    Computer,
    Phone,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Device {
    pub id: &'static str,
    pub name: String,
    pub icon: &'static str,
}

#[derive(Clone, Debug, PartialEq)]
pub struct File {
    pub name: String,
    pub bytes: u64,
    pub hue: Option<u16>,
}

/// A file that arrived, and from whom.
#[derive(Clone, Debug, PartialEq)]
pub struct Got {
    pub file: File,
    pub from: String,
}
