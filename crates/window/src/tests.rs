//! Opens the real window and uses it. Needs a screen: without one, run it under `xvfb-run`.

use crate::{Window, draw, layout};
use gtk::glib;
use gtk::prelude::*;
use gtk4 as gtk;
use std::rc::Rc;
use std::time::{Duration, Instant};

fn open(taps: &str) -> Rc<Window> {
    let app = gtk::Application::new(None::<&str>, gtk::gio::ApplicationFlags::NON_UNIQUE);
    app.register(gtk::gio::Cancellable::NONE).unwrap();
    let window = Window::open(&app, taps);
    // GTK draws in its own time.
    until("the first screen", || draw::named(&top(&window), "page:send").is_some_and(|w| w.is_mapped()));
    window
}

fn top(window: &Window) -> gtk::Widget {
    window.over.clone().upcast()
}

fn until(what: &str, mut there: impl FnMut() -> bool) {
    let end = Instant::now() + Duration::from_secs(8);
    while !there() {
        assert!(Instant::now() < end, "no {what}");
        if !glib::MainContext::default().iteration(false) {
            std::thread::sleep(Duration::from_millis(1));
        }
    }
}

/// All the words in the window.
fn words(from: &gtk::Widget) -> Vec<String> {
    let mut all: Vec<_> = from.downcast_ref::<gtk::Label>().map(|l| l.text().to_string()).into_iter().collect();
    let children = std::iter::successors(from.first_child(), |c| c.next_sibling());
    children.for_each(|c| all.extend(words(&c)));
    all
}

fn shows(window: &Window, text: &str) {
    until(text, || words(&top(window)).iter().any(|w| w == text));
}

fn hides(window: &Window, text: &str) {
    until(&format!("end of {text}"), || !words(&top(window)).iter().any(|w| w == text));
}

fn find<W: IsA<gtk::Widget>>(window: &Window, name: &str) -> W {
    until(name, || draw::named(&top(window), name).is_some());
    draw::named(&top(window), name).unwrap().downcast().ok().unwrap()
}

fn press(window: &Window, act: &str) {
    find::<gtk::Button>(window, act).emit_clicked();
}

fn width_and_place(widget: &gtk::Widget, inside: &gtk::Widget) -> (i32, i32, i32) {
    let place = widget.compute_bounds(inside).unwrap();
    (place.x().round() as i32, place.y().round() as i32, place.width().round() as i32)
}

#[gtk::test]
fn a_file_is_sent_from_the_first_click_to_the_last() {
    let window = open("");
    press(&window, "to:laptop");
    shows(&window, "Holiday plan.pdf");
    assert!(!find::<gtk::Button>(&window, "picked").is_sensitive(), "nothing is chosen yet");
    press(&window, "file:Holiday plan.pdf");
    until("a chosen file", || find::<gtk::Button>(&window, "picked").is_sensitive());
    assert!(find::<gtk::Button>(&window, "file:Holiday plan.pdf").has_css_class("solid"));
    press(&window, "picked");
    shows(&window, "Sending to Old laptop");
    let stop: gtk::Button = find(&window, "stop");
    let amounts = || words(&top(&window)).into_iter().find(|w| w.contains(" of "));
    let first = amounts();
    until("progress", || amounts() != first);
    assert_eq!(find::<gtk::Button>(&window, "stop"), stop, "only the progress is drawn again");
    shows(&window, "Sent to Old laptop");
}

#[gtk::test]
fn typed_names_are_taken_over() {
    let window = open("page:settings");
    let name: gtk::Entry = find(&window, "field:name");
    name.set_text("Studio");
    name.emit_activate();
    until("the new name", || window.shown.borrow().as_ref().is_some_and(|s| format!("{s:?}").contains("Studio")));

    press(&window, "folder");
    shows(&window, "Choose a folder");
    let folder: gtk::Entry = find(&window, "field:new-folder");
    folder.set_text("Work");
    until("time to draw", || !glib::MainContext::default().iteration(false));
    assert_eq!(find::<gtk::Entry>(&window, "field:new-folder"), folder, "typing doesn't draw the field again");
    folder.emit_activate();
    shows(&window, "~/Downloads/Work");
}

#[gtk::test]
fn a_name_is_also_kept_when_the_field_is_left() {
    let window = open("page:settings");
    let name: gtk::Entry = find(&window, "field:name");
    name.grab_focus();
    name.set_text("Attic");
    find::<gtk::Button>(&window, "folder").grab_focus();
    until("the new name", || format!("{:?}", window.shown.borrow()).contains("Attic"));
}

#[gtk::test]
fn a_dialog_takes_the_focus_and_gives_it_back_nowhere_behind() {
    let window = open("page:settings;remove:laptop");
    shows(&window, "Remove Old laptop?");
    let cancel: gtk::Button = find(&window, "leave");
    until("the focus on Cancel", || cancel.has_focus());
    assert!(!window.main.can_focus(), "nothing behind it can be reached");
    press(&window, "forget:laptop");
    hides(&window, "Remove Old laptop?");
    hides(&window, "Old laptop");
    assert!(window.main.can_focus());
    assert!(window.veil.borrow().is_none());
}

#[gtk::test]
fn the_focus_stays_on_what_was_pressed() {
    let window = open("to:laptop");
    let row: gtk::Button = find(&window, "file:Recipe cards.pdf");
    row.grab_focus();
    row.emit_clicked();
    until("a new drawing", || find::<gtk::Button>(&window, "file:Recipe cards.pdf") != row);
    until("the focus", || find::<gtk::Button>(&window, "file:Recipe cards.pdf").has_focus());
}

#[gtk::test]
fn cards_stand_in_as_many_columns_as_fit() {
    gtk::init().unwrap();
    let cards = layout::columns(200);
    for text in ["a", "b", "c"] {
        cards.append(&gtk::Label::new(Some(text)));
    }
    let places = |width: i32| {
        let (high, _, _, _) = cards.measure(gtk::Orientation::Vertical, width);
        cards.size_allocate(&gtk::Allocation::new(0, 0, width, high), -1);
        let all: Vec<_> = std::iter::successors(cards.first_child(), |c| c.next_sibling()).collect();
        let one = all[0].height();
        assert_eq!((high + 14) % (one + 14), 0, "rows with 14 between them");
        all.iter()
            .map(|c| width_and_place(c, cards.upcast_ref()))
            .map(|(x, y, w)| (x, y / one.max(1), w))
            .collect::<Vec<_>>()
    };
    assert_eq!(places(628), [(0, 0, 200), (214, 0, 200), (428, 0, 200)]);
    let two = places(627);
    assert_eq!((two[0].0, two[1].0, two[2].0), (0, 320, 0));
    assert!(two[2].1 >= 1 && two[0].1 == 0 && two[1].1 == 0, "{two:?}");
    let one = places(300);
    assert!(one.iter().all(|c| c.0 == 0 && c.2 == 300), "{one:?}");
}

#[gtk::test]
fn a_dialog_is_never_too_wide_and_stands_in_the_middle() {
    gtk::init().unwrap();
    let inside = gtk::Label::new(Some("x"));
    inside.set_size_request(100, 50);
    let place = |middle: bool, width: i32, height: i32| {
        let whole = layout::at_most(440, middle, &inside);
        whole.measure(gtk::Orientation::Vertical, width);
        whole.size_allocate(&gtk::Allocation::new(0, 0, width, height), -1);
        let at = width_and_place(inside.upcast_ref(), whole.upcast_ref());
        let high = inside.height();
        whole.remove(&inside);
        (at, high)
    };
    assert_eq!(place(true, 1000, 650), ((280, 300, 440), 50));
    assert_eq!(place(true, 300, 650), ((0, 300, 300), 50));
    assert_eq!(place(false, 1000, 650), ((0, 0, 440), 650));
}

#[gtk::test]
fn a_dragged_file_has_its_name_and_size_and_a_folder_does_not_count() {
    let folder = std::env::temp_dir().join(format!("file-drop-drag-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("a b.txt"), "12345").unwrap();
    let file = draw::about(&gtk::gio::File::for_path(folder.join("a b.txt"))).unwrap();
    assert_eq!((&*file.name, file.bytes), ("a b.txt", 5));
    assert!(draw::about(&gtk::gio::File::for_path(&folder)).is_none());
    assert!(draw::about(&gtk::gio::File::for_path(folder.join("gone"))).is_none());
    std::fs::remove_dir_all(&folder).unwrap();
}

#[gtk::test]
fn typing_goes_on_when_the_page_is_drawn_again() {
    let window = open("to:laptop;file:Holiday plan.pdf;picked;page:settings");
    let name: gtk::Entry = find(&window, "field:name");
    name.grab_focus();
    name.set_text("Kitch");
    name.set_position(3);
    shows(&window, "Send (busy)");
    shows(&window, "Send");
    let again: gtk::Entry = find(&window, "field:name");
    assert_ne!(again, name, "it was drawn again");
    assert_eq!((&*again.text(), again.position()), ("Kitch", 3));
    assert!(gtk::prelude::GtkWindowExt::focus(&window.window).is_some_and(|f| f.is_ancestor(&again)));
}

#[gtk::test]
fn closing_a_dialog_goes_back_to_where_it_was_opened() {
    let window = open("page:settings");
    window.window.set_default_size(960, 300);
    let remove: gtk::Button = find(&window, "remove:laptop");
    remove.grab_focus();
    until("a page to scroll", || window.body.vadjustment().upper() > window.body.vadjustment().page_size());
    window.body.vadjustment().set_value(40.0);
    remove.emit_clicked();
    shows(&window, "Remove Old laptop?");
    until("the old place", || window.body.vadjustment().value() == 40.0);
    press(&window, "leave");
    hides(&window, "Remove Old laptop?");
    until("the focus", || find::<gtk::Button>(&window, "remove:laptop").has_focus());
}
