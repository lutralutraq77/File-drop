//! Runs the program as the phone does.

use std::io::{BufRead, BufReader, Write};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

struct Phone {
    program: Child,
    typing: ChildStdin,
    lines: BufReader<ChildStdout>,
}

impl Phone {
    fn start() -> Phone {
        let mut program =
            Command::new(env!("CARGO_BIN_EXE_screens")).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
        let (typing, lines) = (program.stdin.take().unwrap(), BufReader::new(program.stdout.take().unwrap()));
        Phone { program, typing, lines }
    }

    fn line(&mut self) -> String {
        let mut line = String::new();
        self.lines.read_line(&mut line).unwrap();
        line
    }

    /// Says this, and gives the screen that follows.
    fn say(&mut self, what: &str) -> String {
        writeln!(self.typing, "{what}").unwrap();
        self.line()
    }
}

#[test]
fn it_draws_after_every_tap() {
    let mut phone = Phone::start();
    assert!(phone.line().contains(r#""text":"Pick a device""#));
    assert!(phone.say("tap\tpage:settings").contains(r#""value":"Pocket phone""#));
    assert!(phone.say("typing\tname\tMy\tphone\nenter\nshow").contains(r#""value":"My\u0009phone""#));
    assert!(phone.say("tap\tfolder").contains("Choose a folder"));
    // Typing shows nothing by itself, but isn't lost.
    writeln!(phone.typing, "typing\tnew-folder\tWork").unwrap();
    writeln!(phone.typing, "nonsense").unwrap();
    assert!(phone.say("tap\tcreate").contains(r#""text":"Downloads/Work""#));
    let Phone { mut program, typing, .. } = phone;
    drop(typing);
    assert!(program.wait().unwrap().success(), "it ends with the app");
}

#[test]
fn a_transfer_goes_on_by_itself() {
    let mut phone = Phone::start();
    phone.line();
    phone.say("tap\tto:laptop");
    phone.say("tap\tfile:Packing list.txt");
    assert!(phone.say("tap\tpicked").contains("Waiting for Old laptop"));
    assert!(phone.line().contains("Sending to Old laptop"), "the made-up laptop accepts");
    let progress = phone.line();
    assert!(progress.starts_with(r#"{"full":"#), "only the progress: {progress}");
    let mut line = progress;
    while line.starts_with(r#"{"full":"#) {
        line = phone.line();
    }
    assert!(line.contains("Sent to Old laptop"), "{line}");
    phone.program.kill().unwrap();
}
