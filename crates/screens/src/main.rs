//! Runs behind the phone's screens: tells what to draw, one line each, and hears what was tapped or typed.

use contract::On;
use screens::part::Screen;
use screens::{App, wire};
use std::io::{BufRead, Write};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::time::Instant;

fn main() {
    let (tell, heard) = mpsc::channel();
    std::thread::spawn(move || {
        for line in std::io::stdin().lock().lines().map_while(Result::ok) {
            if tell.send(line).is_err() {
                break;
            }
        }
    });
    let (mut app, started) = (App::new(On::Phone), Instant::now());
    let mut shown: Option<Screen> = None;
    loop {
        let screen = app.screen();
        if shown.as_ref() != Some(&screen) {
            let line = match (&shown, screen.progress()) {
                (Some(before), Some(now)) if before.resting() == screen.resting() => wire::progress(now),
                _ => wire::screen(&screen),
            };
            let mut out = std::io::stdout().lock();
            // Without the app there is nobody to draw for.
            if writeln!(out, "{line}").and_then(|()| out.flush()).is_err() {
                return;
            }
            shown = Some(screen);
        }
        let line = match app.next() {
            Some(next) => heard.recv_timeout(next.saturating_sub(started.elapsed())),
            None => heard.recv().map_err(|_| RecvTimeoutError::Disconnected),
        };
        app.at(started.elapsed());
        match line {
            Ok(line) => {
                let mut words = line.splitn(3, '\t');
                match (words.next(), words.next(), words.next()) {
                    (Some("tap"), Some(act), None) => app.tap(act),
                    (Some("typing"), Some(id), Some(text)) => {
                        // Drawing the field again would get in the way of typing. Anything else that changed is drawn.
                        let same = shown.as_ref() == Some(&app.screen());
                        app.typing(id, text);
                        if same {
                            shown = Some(app.screen());
                        }
                    }
                    (Some("enter"), None, None) => app.enter(),
                    // The app came back, or was drawn afresh.
                    (Some("show"), None, None) => shown = None,
                    _ => {}
                }
            }
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return,
        }
    }
}
