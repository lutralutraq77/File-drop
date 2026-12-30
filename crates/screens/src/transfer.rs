//! The page of one sending or receiving, from comparing symbols to how it ended.

use crate::part::{Button, Front, Part, button, row};
use crate::{count, file_row, opens, size, what};
use contract::{SYMBOLS, Stage, Transfer};

/// The page while there is a transfer. `folder` is where files would be saved now.
pub fn body(t: &Transfer, folder: &str) -> Vec<Part> {
    let (name, out) = (&t.with.name, t.sending);
    let heading = |text: String| Part::Heading(text);
    let one = |b: Button| Part::Buttons(vec![b]);
    match t.stage {
        Stage::Pair => {
            let mut parts = vec![
                heading("Same symbols on both screens?".into()),
                Part::Symbols(t.symbols.map(|s| SYMBOLS[usize::from(s)])),
            ];
            if t.confirmed {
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
        Stage::Ask if out => {
            vec![heading(format!("Waiting for {name}")), list(t), one(button("Cancel sending", "stop"))]
        }
        Stage::Ask => vec![
            heading(format!("{name} wants to send you {}", count(t.files.len()))),
            list(t),
            Part::Text(format!("Saves to {folder}.")),
            Part::Buttons(vec![button("Decline", "no"), button("Accept", "yes").solid(true)]),
        ],
        Stage::Run => {
            let all = t.total();
            // Whole blocks, out of twenty
            let full = u128::from(t.through) * 20 / u128::from(all.max(1));
            vec![
                heading(if out { format!("Sending to {name}") } else { format!("Getting files from {name}") }),
                list(t),
                Part::Progress(full.min(20) as u8, format!("{} of {}", size(t.through), size(all))),
                one(button(if out { "Stop sending" } else { "Stop receiving" }, "stop")),
            ]
        }
        Stage::Done if out => {
            vec![
                heading(format!("Sent to {name}")),
                Part::Text(what(&t.files)),
                one(button("Done", "done").solid(true)),
            ]
        }
        Stage::Done => vec![
            heading(format!("Received from {name}")),
            Part::Text(format!("Saved to {}.", t.folder)),
            Part::List(t.files.iter().take(4).map(|f| opens(file_row(f))).collect()),
            one(button("Done", "done").solid(true)),
        ],
        _ => {
            let (title, why) = ending(t);
            let mut buttons = vec![button("Close", "done")];
            if out && t.stage != Stage::Different {
                buttons.push(button("Try again", "retry").solid(true));
            }
            vec![heading(title.into()), Part::Text(why.into()), Part::Buttons(buttons)]
        }
    }
}

/// What went wrong, and what to do about it.
fn ending(t: &Transfer) -> (&'static str, &'static str) {
    match (t.stage, t.sending) {
        (Stage::Late, true) => ("No answer", "Nobody accepted in time."),
        (Stage::Late, false) => ("No answer", "You didn’t answer in time. Ask them to send it again."),
        (Stage::Declined, true) => ("They declined", "Nothing was sent."),
        (Stage::Declined, false) => ("You declined", "Nothing was saved."),
        (Stage::Broke, true) => ("It didn’t arrive", "The connection broke. Move closer to the router and try again."),
        (Stage::Broke, false) => ("It didn’t arrive", "The connection broke. Ask them to send it again."),
        (Stage::Full, true) => ("It didn’t arrive", "The other device is full. Free some space there and try again."),
        (Stage::Full, false) => {
            ("It didn’t arrive", "This device is full. Free some space and ask them to send it again.")
        }
        (Stage::Different, _) => {
            ("Not connected", "The symbols were different, so this may be a stranger’s device. Nothing was sent.")
        }
        _ => ("Stopped", "No files were saved."),
    }
}

/// The first three files, and how many more there are.
fn list(t: &Transfer) -> Part {
    let mut rows: Vec<_> = t.files.iter().take(3).map(file_row).collect();
    if t.files.len() > 3 {
        rows.push(row(Front::None, format!("and {} more", t.files.len() - 3)));
    }
    Part::List(rows)
}
