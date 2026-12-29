//! Where a file that arrives is put. Its name comes from the other device, so it can't be trusted.

use std::fs::{File, OpenOptions};
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

/// Only the last part of the name, without anything that could lead to another folder or hide the file.
pub fn safe_name(name: &str) -> String {
    let last = name.rsplit(['/', '\\']).next().unwrap_or("");
    let clean: String = last.chars().filter(|c| !c.is_control() && !r#"<>:"|?*"#.contains(*c)).collect();
    let clean = clean.trim().trim_start_matches('.');
    if clean.is_empty() { "file".to_string() } else { shorten(clean, 200) }
}

/// Keeps the ending, such as ".jpg", as that says what opens it. Systems allow 255 bytes.
fn shorten(name: &str, most: usize) -> String {
    if name.len() <= most {
        return name.to_string();
    }
    let (stem, end) = split(name);
    let end = if end.len() <= 20 { end } else { "" };
    let mut cut = most - end.len();
    while !stem.is_char_boundary(cut.min(stem.len())) {
        cut -= 1;
    }
    format!("{}{end}", &stem[..cut.min(stem.len())])
}

fn split(name: &str) -> (&str, &str) {
    match name.rfind('.') {
        Some(dot) if dot > 0 => name.split_at(dot),
        _ => (name, ""),
    }
}

/// Makes a new file for `name`. One that is there already is never replaced: the new one becomes "photo (1).jpg".
pub fn new_file(folder: &Path, name: &str) -> io::Result<(PathBuf, File)> {
    let name = safe_name(name);
    let (stem, end) = split(&name);
    for n in 0..10_000 {
        let path = folder.join(if n == 0 { name.clone() } else { format!("{stem} ({n}){end}") });
        match OpenOptions::new().write(true).create_new(true).open(&path) {
            Ok(file) => return Ok((path, file)),
            Err(e) if e.kind() == ErrorKind::AlreadyExists => {}
            Err(e) => return Err(e),
        }
    }
    Err(io::Error::new(ErrorKind::AlreadyExists, "too many files with that name"))
}

#[cfg(test)]
pub(crate) fn test_folder(name: &str) -> PathBuf {
    let folder = std::env::temp_dir().join(format!("file-drop-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).unwrap();
    folder
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_cannot_leave_the_folder() {
        let names = [
            ("photo.jpg", "photo.jpg"),
            ("../../.bashrc", "bashrc"),
            ("/etc/passwd", "passwd"),
            (r"C:\Windows\a.txt", "a.txt"),
            ("..", "file"),
            ("", "file"),
            ("a\n\0b?.txt", "ab.txt"),
            ("Ferien 2026 – Köln.jpg", "Ferien 2026 – Köln.jpg"),
        ];
        for (given, safe) in names {
            assert_eq!(safe_name(given), safe, "{given:?}");
        }
    }

    #[test]
    fn long_names_keep_their_ending() {
        let long = safe_name(&format!("{}.jpeg", "é".repeat(300)));
        assert!(long.len() <= 200 && long.len() >= 198 && long.ends_with("é.jpeg"), "{long}");
        assert_eq!(safe_name(&"a".repeat(300)), "a".repeat(200));
        assert_eq!(safe_name(&"a".repeat(200)), "a".repeat(200));
        assert_eq!(safe_name(&format!("a.{}", "b".repeat(300))), "a");
        let twenty = format!(".{}", "b".repeat(19));
        assert!(safe_name(&format!("{}{twenty}", "a".repeat(300))).ends_with(&twenty));
    }

    #[test]
    fn a_file_that_is_there_stays() {
        let folder = test_folder("stays");
        std::fs::write(folder.join("a.txt"), "old").unwrap();
        let (one, _) = new_file(&folder, "a.txt").unwrap();
        let (two, _) = new_file(&folder, "a.txt").unwrap();
        assert_eq!((one, two), (folder.join("a (1).txt"), folder.join("a (2).txt")));
        assert_eq!(std::fs::read_to_string(folder.join("a.txt")).unwrap(), "old");
        assert!(new_file(&folder.join("missing"), "a.txt").is_err());
        std::fs::remove_dir_all(folder).unwrap();
    }
}
