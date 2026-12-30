//! The screen as one line of JSON, for the phone.

use crate::art::{Art, Pen, icon};
use crate::part::{Button, Part, Row, Screen, Words};
use std::fmt::Write;

fn text(t: &str) -> String {
    let mut out = String::from("\"");
    for c in t.chars() {
        match c {
            '"' | '\\' => out.extend(['\\', c]),
            c if c < ' ' => write!(out, "\\u{:04x}", c as u32).expect("text"),
            c => out.push(c),
        }
    }
    out + "\""
}

fn list<T>(all: &[T], one: impl Fn(&T) -> String) -> String {
    format!("[{}]", all.iter().map(one).collect::<Vec<_>>().join(","))
}

fn button(b: &Button) -> String {
    format!(r#"{{"label":{},"act":{},"solid":{},"enabled":{}}}"#, text(&b.label), text(&b.act), b.solid, b.enabled)
}

fn words(w: &Words) -> String {
    format!(r#"{{"text":{},"mono":{}}}"#, text(&w.text), w.mono)
}

/// Each shape as its colour (-1 for the text's own) and its strokes: "M 1 2 L 3 4 C 1 2 3 4 5 6 Z".
fn art(a: &Art) -> String {
    let pen = |p: &Pen| match p {
        Pen::Move(x, y) => format!("M {x} {y}"),
        Pen::Line(x, y) => format!("L {x} {y}"),
        Pen::Curve([a, b, c, d, e, f]) => format!("C {a} {b} {c} {d} {e} {f}"),
        Pen::Close => "Z".into(),
    };
    let shape = |(colour, pens): &(Option<u32>, Vec<Pen>)| {
        let colour = colour.map_or(-1, i64::from);
        format!(r#"[{colour},"{}"]"#, pens.iter().map(pen).collect::<Vec<_>>().join(" "))
    };
    format!(r#"{{"size":{},"shapes":{}}}"#, a.size, list(&a.shapes, shape))
}

fn row(r: &Row) -> String {
    let front = r.front.art().map_or("null".into(), |a| art(&a));
    format!(
        r#"{{"art":{front},"boxed":{},"title":{},"note":{},"end":{},"act":{},"chosen":{},"button":{}}}"#,
        r.front.boxed(),
        text(&r.title),
        list(&r.note, words),
        text(&r.end),
        r.act.as_deref().map_or("null".into(), text),
        r.chosen,
        r.button.as_ref().map_or("null".into(), button),
    )
}

fn part(p: &Part) -> String {
    let named = |kind: &str, t: &str| format!(r#"{{"kind":"{kind}","text":{}}}"#, text(t));
    match p {
        Part::Heading(t) => named("heading", t),
        Part::Label(t) => named("label", t),
        Part::Text(t) => named("text", t),
        Part::Dim(t) => named("dim", t),
        Part::Problem(t) => named("problem", t),
        Part::Cards(all) => {
            let card = |c: &crate::part::Card| {
                let (name, note, act) = (text(&c.name), text(&c.note), text(&c.act));
                format!(r#"{{"art":{},"name":{name},"note":{note},"act":{act}}}"#, art(&icon(c.icon)))
            };
            format!(r#"{{"kind":"cards","all":{}}}"#, list(all, card))
        }
        Part::List(rows) => format!(r#"{{"kind":"list","all":{}}}"#, list(rows, row)),
        Part::Buttons(all) => format!(r#"{{"kind":"buttons","all":{}}}"#, list(all, button)),
        Part::Choice(all) => format!(r#"{{"kind":"choice","all":{}}}"#, list(all, button)),
        Part::Field { id, label, value, button: b } => {
            let beside = b.as_ref().map_or("null".into(), button);
            format!(
                r#"{{"kind":"field","id":"{id}","label":{},"value":{},"button":{beside}}}"#,
                text(label),
                text(value)
            )
        }
        Part::Symbols(all) => {
            let symbol = |s: &&str| {
                let name = s[..1].to_uppercase() + &s[1..];
                format!(r#"{{"art":{},"name":"{name}"}}"#, art(&icon(s)))
            };
            format!(r#"{{"kind":"symbols","all":{}}}"#, list(all, symbol))
        }
        Part::Progress(full, amount) => format!(r#"{{"kind":"progress","full":{full},"text":{}}}"#, text(amount)),
        Part::Group(all) => format!(r#"{{"kind":"group","all":{}}}"#, list(all, part)),
    }
}

pub fn screen(s: &Screen) -> String {
    let foot = s.foot.as_ref().map_or("null".into(), |(about, buttons)| {
        format!(r#"{{"about":{},"buttons":{}}}"#, list(about, words), list(buttons, button))
    });
    let dialog = s.dialog.as_ref().map_or("null".into(), |d| {
        let (title, body, buttons) = (text(&d.title), list(&d.body, part), list(&d.buttons, button));
        format!(r#"{{"title":{title},"body":{body},"buttons":{buttons}}}"#)
    });
    format!(r#"{{"tabs":{},"body":{},"foot":{foot},"dialog":{dialog}}}"#, list(&s.tabs, button), list(&s.body, part))
}

/// Only how far it is, which changes many times a second.
pub fn progress((full, amount): (u8, &str)) -> String {
    format!(r#"{{"full":{full},"text":{}}}"#, text(amount))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::art::picture;
    use crate::part::{Dialog, Front, button as new, mono, plain, row as new_row};

    #[test]
    fn names_can_not_break_out_of_the_text() {
        assert_eq!(text("a \"b\" \\ é\n\u{1}"), "\"a \\\"b\\\" \\\\ é\\u000a\\u0001\"");
    }

    #[test]
    fn a_whole_screen() {
        let mut file = new_row(Front::File(None), "a.txt");
        (file.note, file.end, file.act, file.chosen) =
            (vec![mono("1 KB"), plain(" from X")], "Open".into(), Some("open:a.txt".into()), true);
        file.button = Some(new("Go", "go").solid(true));
        let s = Screen {
            tabs: vec![new("Send", "page:send").solid(true)],
            narrow: false,
            body: vec![
                Part::Heading("H".into()),
                Part::Group(vec![Part::Dim("D".into()), Part::Choice(vec![])]),
                Part::Progress(3, "1 of 2".into()),
                Part::List(vec![file, new_row(Front::None, "b")]),
                Part::Field { id: "name", label: "Name".into(), value: "V".into(), button: Some(new("Ok", "ok")) },
            ],
            foot: Some((vec![plain("2 files")], vec![new("Off", "off").when(false)])),
            dialog: Some(Dialog { title: "T".into(), body: vec![Part::Problem("P".into())], buttons: vec![] }),
        };
        let doc = art(&icon("doc"));
        assert!(
            doc.starts_with(r#"{"size":24,"shapes":[[-1,"M 6 3 L 14 3 L 18.5 7.5 L 18.5 21 L 6 21 Z M 9 12"#),
            "{doc}"
        );
        let expected = [
            r#"{"tabs":[{"label":"Send","act":"page:send","solid":true,"enabled":true}],"body":["#,
            r#"{"kind":"heading","text":"H"},"#,
            r#"{"kind":"group","all":[{"kind":"dim","text":"D"},{"kind":"choice","all":[]}]},"#,
            r#"{"kind":"progress","full":3,"text":"1 of 2"},"#,
            r#"{"kind":"list","all":[{"art":"#,
            &doc,
            r#","boxed":true,"title":"a.txt","note":[{"text":"1 KB","mono":true},{"text":" from X","mono":false}],"#,
            r#""end":"Open","act":"open:a.txt","chosen":true,"button":{"label":"Go","act":"go","solid":true,"enabled":true}},"#,
            r#"{"art":null,"boxed":false,"title":"b","note":[],"end":"","act":null,"chosen":false,"button":null}]},"#,
            r#"{"kind":"field","id":"name","label":"Name","value":"V","button":{"label":"Ok","act":"ok","solid":false,"enabled":true}}],"#,
            r#""foot":{"about":[{"text":"2 files","mono":false}],"buttons":[{"label":"Off","act":"off","solid":false,"enabled":false}]},"#,
            r#""dialog":{"title":"T","body":[{"kind":"problem","text":"P"}],"buttons":[]}}"#,
        ];
        assert_eq!(screen(&s), expected.concat());
    }

    #[test]
    fn the_other_parts() {
        let boat = art(&icon("boat"));
        let card = crate::part::Card { icon: "boat", name: "N".into(), note: "New".into(), act: "to:n".into() };
        assert_eq!(
            part(&Part::Cards(vec![card])),
            format!(r#"{{"kind":"cards","all":[{{"art":{boat},"name":"N","note":"New","act":"to:n"}}]}}"#)
        );
        let symbols = part(&Part::Symbols(["boat", "star", "key", "cup"]));
        assert!(
            symbols.starts_with(&format!(r#"{{"kind":"symbols","all":[{{"art":{boat},"name":"Boat"}},"#)),
            "{symbols}"
        );
        assert_eq!(part(&Part::Label("L".into())), r#"{"kind":"label","text":"L"}"#);
        assert_eq!(part(&Part::Text("T".into())), r#"{"kind":"text","text":"T"}"#);
        assert_eq!(part(&Part::Buttons(vec![])), r#"{"kind":"buttons","all":[]}"#);
        assert_eq!(progress((4, "x")), r#"{"full":4,"text":"x"}"#);
        assert!(
            art(&picture(120)).starts_with(r#"{"size":60,"shapes":[[8773765,"M 0 0 L 60 0"#),
            "{}",
            art(&picture(120))
        );
    }
}
