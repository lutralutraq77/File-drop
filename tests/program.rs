//! Runs the program itself, as a person and as the Android app would.

use std::io::{BufRead, BufReader, Write};
use std::net::{Ipv4Addr, TcpListener};
use std::path::PathBuf;
use std::process::{Child, ChildStdin, ChildStdout, Command, Output, Stdio};

const PROGRAM: &str = env!("CARGO_BIN_EXE_file-drop");

struct Listener {
    program: Child,
    typing: Option<ChildStdin>,
    lines: BufReader<ChildStdout>,
    port: String,
    folder: PathBuf,
}

impl Listener {
    fn start(test: &str, more: &[&str]) -> Listener {
        let folder = std::env::temp_dir().join(format!("file-drop-program-{test}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join("hello.txt"), "hello there").unwrap();
        // Free a moment ago, so very likely still free.
        let port = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap().local_addr().unwrap().port().to_string();
        let mut program = Command::new(PROGRAM)
            .args(["listen", "--name", "Desk", "--port", &port, "--folder"])
            .arg(folder.join("in"))
            .args(more)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let (typing, lines) = (program.stdin.take(), BufReader::new(program.stdout.take().unwrap()));
        Listener { program, typing, lines, port, folder }
    }

    fn line(&mut self) -> String {
        let mut line = String::new();
        self.lines.read_line(&mut line).unwrap();
        line.trim_end().to_string()
    }

    /// The next line that starts like this.
    fn until(&mut self, start: &str) -> String {
        loop {
            let line = self.line();
            assert!(self.program.try_wait().unwrap().is_none(), "it stopped before {start}");
            if line.starts_with(start) {
                return line;
            }
        }
    }

    fn type_in(&mut self, text: &str) {
        writeln!(self.typing.as_mut().unwrap(), "{text}").unwrap();
    }

    fn send(&self, more: &[&str]) -> Child {
        let file = self.folder.join("hello.txt");
        let args = ["--at", "127.0.0.1", "--port", &self.port, "--name", "Phone"];
        let mut send = Command::new(PROGRAM);
        send.arg("send").arg(file).args(args).args(more).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap()
    }
}

impl Drop for Listener {
    fn drop(&mut self) {
        let _ = self.program.kill();
        let _ = self.program.wait();
        let _ = std::fs::remove_dir_all(&self.folder);
    }
}

fn text(out: &Output) -> String {
    String::from_utf8_lossy(&out.stdout).into_owned()
}

#[test]
fn a_person_sends_and_accepts() {
    let mut desk = Listener::start("person", &[]);
    assert!(desk.line().starts_with("Ready as \"Desk\""));
    let phone = desk.send(&[]);
    assert_eq!(desk.until("Phone"), "Phone wants to send hello.txt (11 bytes). Accept? Type y or n, then Enter:");
    desk.type_in("y");
    let sent = phone.wait_with_output().unwrap();
    assert!(sent.status.success() && text(&sent).contains("Arrived: 11 bytes"), "{sent:?}");
    assert!(desk.until("Saved").contains("hello.txt (11 bytes"));
    assert_eq!(std::fs::read_to_string(desk.folder.join("in/hello.txt")).unwrap(), "hello there");

    let phone = desk.send(&[]);
    desk.until("Phone wants");
    desk.type_in("n");
    assert!(text(&phone.wait_with_output().unwrap()).contains("They declined it."));
    desk.until("Declined.");
    assert_eq!(std::fs::read_dir(desk.folder.join("in")).unwrap().count(), 1);
}

#[test]
fn the_app_sends_and_accepts() {
    let mut desk = Listener::start("app", &["--app"]);
    assert_eq!(desk.line(), "READY");
    let phone = desk.send(&["--app"]);
    assert_eq!(desk.line(), "ASK\t0\tPhone\t11\thello.txt");
    desk.type_in("yes 7");
    desk.type_in("yes 0");
    assert_eq!(text(&phone.wait_with_output().unwrap()), "PROGRESS\t11\t11\nARRIVED\n");
    assert_eq!(desk.line(), "PROGRESS\t11\t11");
    assert_eq!(desk.line(), format!("SAVED\t{}", desk.folder.join("in/hello.txt").display()));

    let phone = desk.send(&["--app"]);
    assert_eq!(desk.line(), "ASK\t1\tPhone\t11\thello.txt");
    desk.type_in("no 1");
    assert_eq!(text(&phone.wait_with_output().unwrap()), "DECLINED\n");
    assert_eq!(desk.line(), "DECLINED");

    // The app is gone, so the program goes too.
    drop(desk.typing.take());
    assert!(desk.program.wait().unwrap().success());
}

#[test]
fn a_stranger_does_not_stop_it() {
    let mut desk = Listener::start("stranger", &["--app"]);
    assert_eq!(desk.line(), "READY");
    let at = format!("127.0.0.1:{}", desk.port);
    std::net::TcpStream::connect(at).unwrap().write_all(b"GET / HTTP/1.1\r\n\r\n").unwrap();
    assert!(desk.line().starts_with("FAILED\tthis isn't File-drop"));
    let phone = desk.send(&["--app"]);
    assert!(desk.line().starts_with("ASK\t1\t"));
    desk.type_in("yes 1");
    assert!(phone.wait_with_output().unwrap().status.success());
}

#[test]
fn mistakes_are_explained() {
    let run = |args: &[&str]| Command::new(PROGRAM).args(args).output().unwrap();
    let help = run(&[]);
    assert!(help.status.success() && text(&help).contains("file-drop send FILE"));
    let gone = run(&["send", "/no/such/file", "--at", "127.0.0.1"]);
    assert!(!gone.status.success() && String::from_utf8_lossy(&gone.stderr).contains("/no/such/file"));
    assert!(!run(&["check", "often"]).status.success());
    let mut desk = Listener::start("taken", &[]);
    desk.line();
    let second = run(&["listen", "--port", &desk.port]);
    assert!(!second.status.success() && String::from_utf8_lossy(&second.stderr).contains("running already"));
}
