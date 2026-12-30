//! Turns the parts of a screen into GTK's widgets.

use crate::{Window, layout};
use gtk::prelude::*;
use gtk::{cairo, gdk, gio};
use gtk4 as gtk;
use screens::art::{Art, Pen, icon};
use screens::data::File;
use screens::part::{Button, Card, Dialog, Front, Part, Row, Screen, Words};
use std::cell::Cell;
use std::rc::Rc;

const PAPER: u32 = 0x121211;
const LINE: u32 = 0x6e6b63;
const INK: u32 = 0xe8e5da;

pub fn empty(inside: &gtk::Box) {
    while let Some(child) = inside.first_child() {
        inside.remove(&child);
    }
}

/// The widget that does this, below `top`.
pub fn named(top: &gtk::Widget, name: &str) -> Option<gtk::Widget> {
    if top.widget_name() == name {
        return Some(top.clone());
    }
    std::iter::successors(top.first_child(), |c| c.next_sibling()).find_map(|c| named(&c, name))
}

fn across(gap: i32) -> gtk::Box {
    gtk::Box::new(gtk::Orientation::Horizontal, gap)
}

fn down(gap: i32) -> gtk::Box {
    gtk::Box::new(gtk::Orientation::Vertical, gap)
}

fn text(shown: &str, look: &[&str]) -> gtk::Label {
    let label = gtk::Label::builder().label(shown).xalign(0.0).wrap(true).wrap_mode(gtk::pango::WrapMode::WordChar);
    label.css_classes(look).build()
}

/// A button without any content yet. Its name is what it does, so that the focus finds it again.
fn bare(window: &Rc<Window>, act: &str) -> gtk::Button {
    let button = gtk::Button::builder().name(act).build();
    let (window, act) = (Rc::downgrade(window), act.to_string());
    button.connect_clicked(move |_| {
        if let Some(window) = window.upgrade() {
            window.change(|app| app.tap(&act));
        }
    });
    button
}

fn press(window: &Rc<Window>, b: &Button) -> gtk::Button {
    let button = bare(window, &b.act);
    button.set_label(&b.label);
    button.set_sensitive(b.enabled);
    if b.solid {
        button.add_css_class("solid");
    }
    button
}

fn button(window: &Rc<Window>, b: &Button) -> gtk::Button {
    let button = press(window, b);
    button.add_css_class("button");
    button
}

fn pressed(yes: bool) -> gtk::accessible::State {
    gtk::accessible::State::Pressed(if yes { gtk::AccessibleTristate::True } else { gtk::AccessibleTristate::False })
}

/// Joined buttons, one of them chosen.
fn choice(window: &Rc<Window>, all: &[Button], wide: bool) -> gtk::Box {
    let inside = across(0);
    inside.add_css_class("choice");
    inside.set_homogeneous(wide);
    for b in all {
        let button = press(window, b);
        button.set_hexpand(wide);
        button.update_state(&[pressed(b.solid)]);
        inside.append(&button);
    }
    inside
}

pub fn tabs(window: &Rc<Window>, all: &[Button]) -> gtk::Box {
    let inside = layout::at_most(460, false, &choice(window, all, true));
    inside.add_css_class("tabs");
    inside
}

fn ink(to: &cairo::Context, colour: u32) {
    let part = |shift: u32| f64::from(colour >> shift & 0xff) / 255.0;
    to.set_source_rgb(part(16), part(8), part(0));
}

/// An icon or a picture, `size` wide and high.
fn art(art: Art, size: i32) -> gtk::DrawingArea {
    let area = gtk::DrawingArea::builder().content_width(size).content_height(size).valign(gtk::Align::Center);
    let area = area.accessible_role(gtk::AccessibleRole::Presentation).build();
    area.set_draw_func(move |area, to, _, _| {
        #[allow(deprecated)] // The new way needs GTK 4.10.
        let now = area.style_context().color();
        draw_art(to, &art, size, [now.red(), now.green(), now.blue()]);
    });
    area
}

/// The lines without a colour of their own get `own`.
pub fn draw_art(to: &cairo::Context, art: &Art, size: i32, own: [f32; 3]) {
    let scale = f64::from(size) / f64::from(art.size);
    let at = |v: f32| f64::from(v) * scale;
    for (colour, pens) in &art.shapes {
        for pen in pens {
            match pen {
                Pen::Move(x, y) => to.move_to(at(*x), at(*y)),
                Pen::Line(x, y) => to.line_to(at(*x), at(*y)),
                Pen::Curve(c) => to.curve_to(at(c[0]), at(c[1]), at(c[2]), at(c[3]), at(c[4]), at(c[5])),
                Pen::Close => to.close_path(),
            }
        }
        let drawn = if let Some(colour) = colour {
            ink(to, *colour);
            to.fill()
        } else {
            let [red, green, blue] = own.map(f64::from);
            to.set_source_rgb(red, green, blue);
            to.set_line_width(1.5);
            to.stroke()
        };
        drawn.expect("the screen can be drawn on");
    }
}

fn words(all: &[Words], look: &str) -> gtk::Box {
    let line = across(0);
    line.add_css_class(look);
    for w in all {
        let label = text(&w.text, if w.mono { &["mono"] } else { &[] });
        label.set_wrap(false);
        line.append(&label);
    }
    line
}

fn row(window: &Rc<Window>, r: &Row) -> gtk::Widget {
    let inside = across(14);
    if let Some(drawing) = r.front.art() {
        if let Front::File(hue) = r.front {
            let size = if hue.is_some() { 38 } else { 16 };
            let picture = art(drawing, size);
            picture.set_halign(gtk::Align::Center);
            picture.set_hexpand(true);
            let thumb = across(0);
            thumb.add_css_class("thumb");
            thumb.set_hexpand(false);
            thumb.set_valign(gtk::Align::Center);
            thumb.append(&picture);
            inside.append(&thumb);
        } else {
            inside.append(&art(drawing, 16));
        }
    }
    let about = down(0);
    about.set_hexpand(true);
    about.set_valign(gtk::Align::Center);
    about.append(&text(&r.title, &["title"]));
    if !r.note.is_empty() {
        about.append(&words(&r.note, "note"));
    }
    inside.append(&about);
    if !r.end.is_empty() {
        inside.append(&gtk::Label::new(Some(&r.end)));
    }
    if let Some(b) = &r.button {
        let button = button(window, b);
        button.set_valign(gtk::Align::Center);
        button.update_property(&[gtk::accessible::Property::Label(&format!("{}: {}", b.label, r.title))]);
        inside.append(&button);
    }
    let whole: gtk::Widget = match &r.act {
        Some(act) => {
            let button = bare(window, act);
            button.set_child(Some(&inside));
            button.update_state(&[pressed(r.chosen)]);
            button.upcast()
        }
        None => inside.upcast(),
    };
    whole.add_css_class("row");
    if r.chosen {
        whole.add_css_class("solid");
    }
    if r.note.is_empty() && r.button.is_none() {
        whole.add_css_class("small");
    }
    whole
}

fn card(window: &Rc<Window>, c: &Card) -> gtk::Button {
    let name = across(14);
    name.append(&art(icon(c.icon), 32));
    name.append(&text(&c.name, &["name"]));
    let note = text(&c.note, &["note"]);
    note.set_vexpand(true);
    note.set_valign(gtk::Align::End);
    let inside = down(14);
    inside.append(&name);
    inside.append(&note);
    let button = bare(window, &c.act);
    button.add_css_class("card");
    button.set_child(Some(&inside));

    let drop = gtk::DropTarget::new(gdk::FileList::static_type(), gdk::DragAction::COPY);
    let (window, to) = (Rc::downgrade(window), c.act.trim_start_matches("to:").to_string());
    drop.connect_drop(move |_, value, _, _| {
        let (Some(window), Ok(list)) = (window.upgrade(), value.get::<gdk::FileList>()) else { return false };
        let files: Vec<File> = list.files().iter().filter_map(about).collect();
        let some = !files.is_empty();
        window.change(|app| app.dropped(&to, files));
        some
    });
    button.add_controller(drop);
    button
}

/// A dragged file's name and size. Folders are left out.
pub fn about(file: &gio::File) -> Option<File> {
    let info = file.query_info("standard::*", gio::FileQueryInfoFlags::NONE, gio::Cancellable::NONE).ok()?;
    let is_file = info.file_type() == gio::FileType::Regular;
    is_file.then(|| File { name: info.display_name().into(), bytes: info.size().max(0) as u64, hue: None })
}

/// Twenty blocks: the full ones, the dashed one that is being filled, and the empty ones.
pub fn draw_blocks(to: &cairo::Context, width: i32, height: i32, full: u8) {
    let each = (f64::from(width) + 3.0) / 20.0;
    for n in 0..20 {
        // Whole pixels, so that the lines stay sharp
        let (left, right) = ((f64::from(n) * each).round(), (f64::from(n + 1) * each - 3.0).round());
        if n < full {
            ink(to, INK);
            to.rectangle(left, 0.0, right - left, height.into());
            to.fill().expect("the screen can be drawn on");
            continue;
        }
        ink(to, if n == full { INK } else { LINE });
        to.set_line_width(1.0);
        to.set_dash(if n == full { &[3.0, 2.0] } else { &[] }, 0.0);
        to.rectangle(left + 0.5, 0.5, right - left - 1.0, f64::from(height) - 1.0);
        to.stroke().expect("the screen can be drawn on");
    }
}

/// What changes while a file is under way.
pub struct Progress {
    blocks: gtk::DrawingArea,
    full: Rc<Cell<u8>>,
    amount: gtk::Label,
}

impl Progress {
    fn new() -> Progress {
        let full = Rc::new(Cell::new(0));
        let blocks = gtk::DrawingArea::builder().content_height(18).hexpand(true);
        let blocks = blocks.accessible_role(gtk::AccessibleRole::ProgressBar).build();
        let count = full.clone();
        blocks.set_draw_func(move |_, to, width, height| draw_blocks(to, width, height, count.get()));
        Progress { blocks, full, amount: text("", &["mono"]) }
    }

    pub fn set(&self, full: u8, amount: &str) {
        self.amount.set_label(amount);
        if self.full.replace(full) != full {
            self.blocks.queue_draw();
        }
        self.blocks.update_property(&[
            gtk::accessible::Property::ValueMax(20.0),
            gtk::accessible::Property::ValueNow(full.into()),
            gtk::accessible::Property::ValueText(amount),
        ]);
    }
}

fn field(window: &Rc<Window>, id: &'static str, label: &str, value: &str, beside: Option<&Button>) -> gtk::Box {
    let entry = gtk::Entry::builder().name(format!("field:{id}")).text(value).hexpand(true).build();
    entry.update_property(&[gtk::accessible::Property::Label(label)]);
    let typing = Rc::downgrade(window);
    entry.connect_changed(move |e| {
        if let Some(window) = typing.upgrade() {
            window.typing(id, &e.text());
        }
    });
    let (window_now, act) = (Rc::downgrade(window), beside.map(|b| b.act.clone()));
    entry.connect_activate(move |_| {
        if let Some(window) = window_now.upgrade() {
            window.change(|app| if let Some(act) = &act { app.tap(act) } else { app.enter() });
        }
    });
    let leaving = gtk::EventControllerFocus::new();
    let window_now = Rc::downgrade(window);
    leaving.connect_leave(move |_| {
        if let Some(window) = window_now.upgrade() {
            window.left_field();
        }
    });
    entry.add_controller(leaving);
    let inside = down(6);
    inside.append(&text(label, &["label"]));
    let line = across(14);
    line.append(&entry);
    if let Some(b) = beside {
        let button = button(window, b);
        button.add_css_class("beside");
        line.append(&button);
    }
    inside.append(&line);
    inside
}

/// One part, below the others. Hands back the progress if it has any.
fn part(window: &Rc<Window>, p: &Part, inside: &gtk::Box, progress: &mut Option<Progress>) {
    match p {
        Part::Heading(t) => inside.append(&text(t, &["heading"])),
        Part::Label(t) => inside.append(&text(t, &["label"])),
        Part::Text(t) => inside.append(&text(t, &[])),
        Part::Dim(t) => inside.append(&text(t, &["dim"])),
        Part::Problem(t) => {
            let label =
                gtk::Label::builder().label(t).xalign(0.0).wrap(true).accessible_role(gtk::AccessibleRole::Alert);
            inside.append(&label.build());
        }
        Part::Cards(all) => {
            let cards = layout::columns(236);
            all.iter().for_each(|c| cards.append(&card(window, c)));
            inside.append(&cards);
        }
        Part::List(rows) => {
            let list = down(0);
            list.add_css_class("list");
            rows.iter().for_each(|r| list.append(&row(window, r)));
            inside.append(&list);
        }
        Part::Buttons(all) => {
            let line = across(14);
            line.add_css_class("buttons");
            all.iter().for_each(|b| line.append(&button(window, b)));
            inside.append(&line);
        }
        Part::Choice(all) => {
            let joined = choice(window, all, false);
            joined.set_halign(gtk::Align::Start);
            inside.append(&joined);
        }
        Part::Field { id, label, value, button } => inside.append(&field(window, id, label, value, button.as_ref())),
        Part::Symbols(all) => {
            let line = across(0);
            line.add_css_class("symbols");
            line.set_homogeneous(true);
            for symbol in all {
                let one = down(8);
                let drawing = art(icon(symbol), 48);
                drawing.set_halign(gtk::Align::Center);
                one.append(&drawing);
                one.append(&gtk::Label::new(Some(&(symbol[..1].to_uppercase() + &symbol[1..]))));
                line.append(&one);
            }
            inside.append(&line);
        }
        Part::Progress(full, amount) => {
            let new = Progress::new();
            new.set(*full, amount);
            inside.append(&new.blocks);
            inside.append(&new.amount);
            *progress = Some(new);
        }
        Part::Group(all) => {
            let group = down(6);
            group.add_css_class("group");
            all.iter().for_each(|p| part(window, p, &group, progress));
            inside.append(&group);
        }
    }
}

fn parts(window: &Rc<Window>, all: &[Part]) -> (gtk::Box, Option<Progress>) {
    let groups = all.iter().all(|p| matches!(p, Part::Group(_)));
    let inside = down(if groups { 20 } else { 14 });
    let mut progress = None;
    all.iter().for_each(|p| part(window, p, &inside, &mut progress));
    (inside, progress)
}

pub fn body(window: &Rc<Window>, screen: &Screen) -> (gtk::Box, Option<Progress>) {
    let (inside, progress) = parts(window, &screen.body);
    let inside = if screen.narrow { layout::at_most(520, false, &inside) } else { inside };
    inside.add_css_class("body");
    (inside, progress)
}

pub fn foot(window: &Rc<Window>, about: &[Words], buttons: &[Button]) -> gtk::Box {
    let line = across(14);
    line.add_css_class("foot");
    let left = across(4);
    left.set_hexpand(true);
    for w in about {
        let label = text(&w.text, if w.mono { &["mono", "dim"] } else { &["bold"] });
        label.set_wrap(!w.mono);
        left.append(&label);
    }
    line.append(&left);
    buttons.iter().for_each(|b| line.append(&button(window, b)));
    line
}

/// Fine dots that push what is behind them into the background.
pub fn draw_dots(to: &cairo::Context, width: i32, height: i32) {
    ink(to, PAPER);
    for y in (0..height).step_by(4) {
        for x in (0..width).step_by(4) {
            for (dx, dy, size) in [(0, 0, 2.0), (2, 2, 2.0), (2, 0, 1.0), (0, 2, 1.0)] {
                to.rectangle((x + dx).into(), (y + dy).into(), size, size);
            }
        }
    }
    to.fill().expect("the screen can be drawn on");
}

/// The dialog with fine dots over the rest of the window, and the button that has the focus.
pub fn dialog(window: &Rc<Window>, d: &Dialog) -> (gtk::Widget, gtk::Button) {
    let dots = gtk::DrawingArea::builder().hexpand(true).vexpand(true).build();
    dots.set_draw_func(|_, to, width, height| draw_dots(to, width, height));

    let side = |w: &gtk::Widget| {
        w.set_margin_start(20);
        w.set_margin_end(20);
    };
    let title = text(&d.title, &["heading"]);
    title.set_margin_top(20);
    side(title.upcast_ref());
    let (body, _) = parts(window, &d.body);
    body.set_margin_top(20);
    side(body.upcast_ref());
    let scroll = gtk::ScrolledWindow::builder().hscrollbar_policy(gtk::PolicyType::Never).child(&body);
    let scroll = scroll.propagate_natural_height(true).build();
    let line = across(14);
    line.set_margin_top(20);
    line.set_margin_bottom(20);
    side(line.upcast_ref());
    let buttons: Vec<gtk::Button> = d.buttons.iter().map(|b| button(window, b)).collect();
    for (n, b) in buttons.iter().enumerate() {
        b.set_hexpand(n + 1 == buttons.len());
        b.set_width_request(if n + 1 == buttons.len() { -1 } else { 129 });
        line.append(b);
    }
    let inside = down(0);
    inside.add_css_class("dialog");
    inside.append(&title);
    inside.append(&scroll);
    inside.append(&line);
    inside.set_accessible_role(gtk::AccessibleRole::Dialog);
    inside.update_property(&[gtk::accessible::Property::Label(&d.title)]);

    let middle = layout::at_most(440, true, &inside);
    middle.set_margin_start(14);
    middle.set_margin_end(14);
    middle.set_margin_top(14);
    middle.set_margin_bottom(14);
    let veil = gtk::Overlay::builder().child(&dots).build();
    veil.add_overlay(&middle);
    (veil.upcast(), buttons[0].clone())
}
