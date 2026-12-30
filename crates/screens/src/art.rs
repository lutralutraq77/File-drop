//! The icons and the made-up pictures, as lines and curves that any screen can draw.

use std::f32::consts::{PI, TAU};

/// One stroke of the pen, on a square of [`Art::size`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Pen {
    Move(f32, f32),
    Line(f32, f32),
    Curve([f32; 6]),
    Close,
}

/// A line drawing in the text's colour, or shapes in colours of their own.
#[derive(Clone, Debug, PartialEq)]
pub struct Art {
    pub size: f32,
    /// Each with its colour (red, green, blue), or `None` for an outline in the text's colour.
    pub shapes: Vec<(Option<u32>, Vec<Pen>)>,
}

/// Every icon, by name, on a square of 24.
const ICONS: [(&str, &str); 15] = [
    ("phone", "M6.5 2.5h11v19h-11zM10.5 18.5h3"),
    ("pc", "M2.5 4h19v12.5h-19zM8.5 20.5h7M12 16.5v4"),
    ("laptop", "M4.5 5h15v10.5h-15zM2 19h20"),
    ("tablet", "M4 3h16v18h-16zM11 18h2"),
    ("folder", "M3 7a2 2 0 0 1 2-2h4l2 2.5h8a2 2 0 0 1 2 2V17a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z"),
    ("doc", "M6 3h8l4.5 4.5V21H6zM9 12h6M9 16h6"),
    ("back", "m14.5 5-7 7 7 7"),
    ("star", "m12 3 2.7 5.9 6.3.7-4.7 4.3 1.3 6.3L12 17l-5.6 3.2 1.3-6.3L3 9.6l6.3-.7z"),
    ("moon", "M19.5 14.5A8.5 8.5 0 1 1 9.5 4.5a7 7 0 0 0 10 10z"),
    ("key", "M3.5 8a4.5 4.5 0 1 0 9 0a4.5 4.5 0 1 0 -9 0zM11.5 11.5l8.5 8.5M16 16l2.5-2.5"),
    ("bell", "M5 17c1.5-2 2-4 2-7a5 5 0 0 1 10 0c0 3 .5 5 2 7zM10 20.5h4"),
    ("house", "m3 11.5 9-8 9 8M5.5 10v10.5h13V10M10 20v-6h4v6"),
    ("cup", "M4.5 7H17v7a5 5 0 0 1-5 5H9.5a5 5 0 0 1-5-5zM17 9h1.5a2.5 2.5 0 0 1 0 5H17"),
    ("flag", "M5.5 21V4c5-2.5 8 2.5 14 0v9.5c-6 2.5-9-2.5-14 0"),
    ("boat", "M3 15.5h18l-3 5H6zM12 3v12.5M12 4l6.5 9H12z"),
];

/// The symbols that two new devices compare.
pub const SYMBOLS: [&str; 8] = ["star", "moon", "key", "bell", "house", "cup", "flag", "boat"];

pub fn icon(name: &str) -> Art {
    let path = ICONS.iter().find(|(n, _)| *n == name).unwrap_or_else(|| panic!("no icon called {name}")).1;
    Art { size: 24.0, shapes: vec![(None, pens(path))] }
}

/// A made-up photo: a sun and hills, in shades around `hue`.
pub fn picture(hue: u16) -> Art {
    let hue = f32::from(hue);
    let shape = |h: f32, s: f32, l: f32, path: &str| (Some(colour(hue + h, s, l)), pens(path));
    Art {
        size: 60.0,
        shapes: vec![
            shape(0.0, 0.6, 0.7, "M0 0h60v60H0z"),
            shape(35.0, 0.8, 0.86, "M34 18a8 8 0 1 0 16 0a8 8 0 1 0-16 0z"),
            shape(15.0, 0.4, 0.48, "M0 40 18 22l14 14 9-8 19 17v15H0z"),
            shape(25.0, 0.42, 0.28, "M0 48c12-6.667 23.333-6.667 34 0s19.333 6.667 26 -2v14H0z"),
        ],
    }
}

fn colour(hue: f32, saturation: f32, light: f32) -> u32 {
    let part = |n: f32| {
        let k = (n + hue / 30.0) % 12.0;
        let c = light - saturation * light.min(1.0 - light) * (k - 3.0).min(9.0 - k).clamp(-1.0, 1.0);
        (c * 255.0).round() as u32
    };
    part(0.0) << 16 | part(8.0) << 8 | part(4.0)
}

/// Reads the path of an SVG drawing. Its arcs must be parts of circles.
fn pens(path: &str) -> Vec<Pen> {
    let mut words = Vec::new();
    let mut number = String::new();
    for c in path.chars() {
        let goes_on = c.is_ascii_digit() || c == '.' && !number.contains('.') || c == '-' && number.is_empty();
        if !goes_on && !number.is_empty() {
            words.push(Err(number.parse::<f32>().expect("a number")));
            number.clear();
        }
        if c.is_ascii_alphabetic() {
            words.push(Ok(c));
        } else if c.is_ascii_digit() || c == '.' || c == '-' {
            number.push(c);
        }
    }
    if !number.is_empty() {
        words.push(Err(number.parse::<f32>().expect("a number")));
    }

    let (mut out, mut at, mut start, mut bend) = (Vec::new(), (0.0, 0.0), (0.0, 0.0), (0.0, 0.0));
    let (mut order, mut i) = ('M', 0);
    while i < words.len() {
        if let Ok(c) = words[i] {
            order = c;
            i += 1;
        }
        let from = if order.is_ascii_lowercase() { at } else { (0.0, 0.0) };
        let mut next = || {
            i += 1;
            words[i - 1].expect_err("a number")
        };
        let mut turned = None;
        match order.to_ascii_lowercase() {
            'm' => {
                at = (from.0 + next(), from.1 + next());
                start = at;
                out.push(Pen::Move(at.0, at.1));
                order = if order == 'm' { 'l' } else { 'L' };
            }
            'l' => at = (from.0 + next(), from.1 + next()),
            'h' => at.0 = from.0 + next(),
            'v' => at.1 = from.1 + next(),
            'c' | 's' => {
                let mirrored = (2.0 * at.0 - bend.0, 2.0 * at.1 - bend.1);
                let first =
                    if order.eq_ignore_ascii_case(&'c') { (from.0 + next(), from.1 + next()) } else { mirrored };
                let second = (from.0 + next(), from.1 + next());
                at = (from.0 + next(), from.1 + next());
                out.push(Pen::Curve([first.0, first.1, second.0, second.1, at.0, at.1]));
                turned = Some(second);
            }
            'a' => {
                let radius = next();
                let (_, _, large, sweep) = (next(), next(), next() == 1.0, next() == 1.0);
                let to = (from.0 + next(), from.1 + next());
                arc(&mut out, at, to, radius, large, sweep);
                at = to;
                turned = Some(at);
            }
            'z' => {
                out.push(Pen::Close);
                at = start;
            }
            other => panic!("can't draw {other}"),
        }
        if matches!(order.to_ascii_lowercase(), 'h' | 'v')
            || order.eq_ignore_ascii_case(&'l') && !matches!(out.last(), Some(Pen::Move(x, y)) if (*x, *y) == at)
        {
            out.push(Pen::Line(at.0, at.1));
        }
        bend = turned.unwrap_or(at);
    }
    out
}

/// Part of a circle, as curves of at most a quarter turn each.
fn arc(out: &mut Vec<Pen>, from: (f32, f32), to: (f32, f32), radius: f32, large: bool, sweep: bool) {
    let (dx, dy) = ((to.0 - from.0) / 2.0, (to.1 - from.1) / 2.0);
    let half = dx.hypot(dy);
    let radius = radius.max(half);
    let away = (radius * radius - half * half).max(0.0).sqrt() / half * if large == sweep { -1.0 } else { 1.0 };
    let middle = (from.0 + dx - dy * away, from.1 + dy + dx * away);
    let begin = (from.1 - middle.1).atan2(from.0 - middle.0);
    let mut turn = (to.1 - middle.1).atan2(to.0 - middle.0) - begin;
    if sweep && turn <= 0.0 {
        turn += TAU;
    } else if !sweep && turn >= 0.0 {
        turn -= TAU;
    }
    let pieces = (turn.abs() / (PI / 2.0) - 0.001).ceil().max(1.0);
    let step = turn / pieces;
    let handle = 4.0 / 3.0 * (step / 4.0).tan() * radius;
    for n in 0..pieces as u32 {
        let (a, b) = (begin + step * n as f32, begin + step * (n + 1) as f32);
        let on = |t: f32| (middle.0 + radius * t.cos(), middle.1 + radius * t.sin());
        let (p, q) = (on(a), on(b));
        out.push(Pen::Curve([
            p.0 - handle * a.sin(),
            p.1 + handle * a.cos(),
            q.0 + handle * b.sin(),
            q.1 - handle * b.cos(),
            q.0,
            q.1,
        ]));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(pen: Pen, x: f32, y: f32) {
        let end = match pen {
            Pen::Move(x, y) | Pen::Line(x, y) => (x, y),
            Pen::Curve(c) => (c[4], c[5]),
            Pen::Close => panic!("no place"),
        };
        assert!((end.0 - x).abs() < 0.01 && (end.1 - y).abs() < 0.01, "{end:?} is not {x} {y}");
    }

    #[test]
    fn lines_go_where_the_path_says() {
        use Pen::*;
        assert_eq!(
            pens("M2 3h4v5H1V2z"),
            [Move(2.0, 3.0), Line(6.0, 3.0), Line(6.0, 8.0), Line(1.0, 8.0), Line(1.0, 2.0), Close]
        );
        assert_eq!(pens("m1 1 2 0-1-1.5"), [Move(1.0, 1.0), Line(3.0, 1.0), Line(2.0, -0.5)]);
        assert_eq!(pens("M.5.5 1 1"), [Move(0.5, 0.5), Line(1.0, 1.0)]);
        assert_eq!(pens("M1 1zl2 2"), [Move(1.0, 1.0), Close, Line(3.0, 3.0)]);
    }

    #[test]
    fn a_smooth_curve_mirrors_the_one_before() {
        let drawn = pens("M0 0c1 2 3 2 4 0s3-2 4 0");
        assert_eq!(drawn[2], Pen::Curve([5.0, -2.0, 7.0, -2.0, 8.0, 0.0]));
    }

    #[test]
    fn arcs_turn_the_right_way_and_end_in_the_right_place() {
        let quarter = pens("M1 0a1 1 0 0 1-1 1");
        assert_eq!(quarter.len(), 2);
        close(quarter[1], 0.0, 1.0);
        let Pen::Curve(c) = quarter[1] else { panic!() };
        assert!((c[0] - 1.0).abs() < 0.01 && c[1] > 0.5, "it leaves (1, 0) downwards: {c:?}");
        let rest = pens("M1 0a1 1 0 1 0-1 1");
        assert_eq!(rest.len(), 4, "three quarters the other way");
        close(rest[1], 0.0, -1.0);
        close(rest[3], 0.0, 1.0);
    }

    #[test]
    fn every_icon_stays_on_its_square() {
        for (name, _) in ICONS {
            for pen in &icon(name).shapes[0].1 {
                let all = match pen {
                    Pen::Move(x, y) | Pen::Line(x, y) => vec![*x, *y],
                    Pen::Curve(c) => c.to_vec(),
                    Pen::Close => vec![],
                };
                assert!(all.iter().all(|v| (0.0..=24.0).contains(v)), "{name}: {pen:?}");
            }
        }
        assert!(SYMBOLS.iter().all(|s| !icon(s).shapes.is_empty()));
    }

    #[test]
    fn colours_come_out_as_on_the_web() {
        assert_eq!(colour(0.0, 1.0, 0.5), 0xff0000);
        assert_eq!(colour(120.0, 0.6, 0.7), 0x85e085);
        assert_eq!(colour(385.0, 0.42, 0.28), 0x654229, "past a full circle");
        assert_eq!(picture(20).shapes.len(), 4);
    }

    /// Where a curve is halfway.
    fn halfway(from: (f32, f32), [a, b, c, d, e, f]: [f32; 6]) -> (f32, f32) {
        ((from.0 + 3.0 * a + 3.0 * c + e) / 8.0, (from.1 + 3.0 * b + 3.0 * d + f) / 8.0)
    }

    /// Draws an arc from the right-hand side of a circle, and checks that all of it is on that circle.
    #[track_caller]
    fn on_the_circle(path: &str, middle: (f32, f32), radius: f32, ends: &[(f32, f32)]) {
        let all = pens(path);
        let Pen::Move(x, y) = all[0] else { panic!() };
        let mut at = (x, y);
        assert_eq!(all.len() - 1, ends.len(), "{all:?}");
        for (pen, end) in all[1..].iter().zip(ends) {
            let Pen::Curve(c) = pen else { panic!("{pen:?}") };
            let half = halfway(at, *c);
            assert!(((half.0 - middle.0).hypot(half.1 - middle.1) - radius).abs() < 0.01, "{half:?} of {all:?}");
            at = (c[4], c[5]);
            assert!((at.0 - end.0).hypot(at.1 - end.1) < 0.01, "{at:?} isn't {end:?}");
        }
    }

    #[test]
    fn arcs_are_round() {
        // A quarter, down and to the left
        on_the_circle("M20 10a10 10 0 0 1-10 10", (10.0, 10.0), 10.0, &[(10.0, 20.0)]);
        // The same two ends, around the other middle
        on_the_circle("M20 10a10 10 0 0 0-10 10", (20.0, 20.0), 10.0, &[(10.0, 20.0)]);
        // The long way round
        on_the_circle("M20 10A10 10 0 1 0 10 20", (10.0, 10.0), 10.0, &[(10.0, 0.0), (0.0, 10.0), (10.0, 20.0)]);
        on_the_circle("M20 10a10 10 0 1 1-10 10", (20.0, 20.0), 10.0, &[(30.0, 20.0), (20.0, 30.0), (10.0, 20.0)]);
        // A half circle, larger than its radius says
        on_the_circle("M20 10a1 1 0 0 1-20 0", (10.0, 10.0), 10.0, &[(10.0, 20.0), (0.0, 10.0)]);
    }
}
