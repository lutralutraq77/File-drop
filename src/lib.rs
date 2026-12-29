//! Finds devices on the same network and sends files between them.
//!
//! This is the test for step 1: does a computer find a phone, every time, and does a file arrive? Nothing is
//! encrypted yet, so it is for trying out at home and not for private files.

pub mod find;
pub mod place;
pub mod transfer;

/// Used for both finding (UDP) and sending (TCP), so a firewall needs one opening.
pub const PORT: u16 = 47_816;

/// A name for showing: no control characters, so that nobody can send line breaks or colour codes, and not endless.
pub fn tidy(name: &str) -> String {
    let clean: String = name.chars().filter(|c| !c.is_control()).take(60).collect();
    let clean = clean.trim();
    if clean.is_empty() { "Unnamed device".to_string() } else { clean.to_string() }
}

#[cfg(test)]
mod tests {
    use super::tidy;

    #[test]
    fn names_are_safe_to_show() {
        assert_eq!(tidy(" Pixel\t9\n\x1b[31m "), "Pixel9[31m");
        assert_eq!(tidy("é".repeat(100).as_str()), "é".repeat(60));
        assert_eq!(tidy("\n "), "Unnamed device");
    }
}
