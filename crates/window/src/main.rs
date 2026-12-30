//! File-drop's window on the computer. It draws what [`screens`] describes, and ends when it is closed.

mod draw;
mod layout;
#[cfg(test)]
mod tests;

use background::Remote;
use contract::On;
use gtk::prelude::*;
use gtk::{gdk, gio, glib};
use gtk4 as gtk;
use screens::{App, part::Screen};
use std::cell::{Cell, RefCell};
use std::os::fd::RawFd;
use std::rc::Rc;
use std::time::{Duration, Instant};

fn main() -> glib::ExitCode {
    // Drawn by the processor: these still screens don't need the graphics card, and it saves a lot of memory.
    if std::env::var_os("GSK_RENDERER").is_none() {
        // SAFETY: nothing else runs yet.
        unsafe { std::env::set_var("GSK_RENDERER", "cairo") };
    }
    let app = gtk::Application::new(Some("io.github.lutralutraq77.FileDrop"), gio::ApplicationFlags::default());
    app.connect_startup(|_| {
        let style = gtk::CssProvider::new();
        style.load_from_data(include_str!("style.css"));
        let display = gdk::Display::default().expect("a screen");
        gtk::style_context_add_provider_for_display(&display, &style, gtk::STYLE_PROVIDER_PRIORITY_USER);
        if let Some(settings) = gtk::Settings::default() {
            settings.set_gtk_enable_animations(false);
        }
    });
    app.connect_activate(|app| match app.active_window() {
        Some(window) => window.present(),
        None => match Remote::connect(background::start) {
            Ok(engine) => {
                let taps = std::env::var("FILE_DROP_TAPS").unwrap_or_default();
                Window::open(app, App::with(On::Computer, Box::new(engine)), &taps);
            }
            Err(why) => {
                eprintln!("File-drop's background part doesn't answer: {why}");
                std::process::exit(1);
            }
        },
    });
    app.run()
}

struct Window {
    app: RefCell<App>,
    started: Instant,
    window: gtk::ApplicationWindow,
    tabs: gtk::Box,
    /// What scrolls, and what is in it. The page stays the same widget, so that it doesn't jump to the top.
    body: gtk::ScrolledWindow,
    page: gtk::Box,
    foot: gtk::Box,
    main: gtk::Box,
    over: gtk::Overlay,
    veil: RefCell<Option<gtk::Widget>>,
    /// What the app says now, and what was last drawn as a whole.
    shown: RefCell<Option<Screen>>,
    drawn: RefCell<Option<Screen>>,
    to_draw: Cell<bool>,
    drawing: Cell<bool>,
    /// What had the focus before a dialog opened.
    back_to: RefCell<Option<glib::GString>>,
    progress: RefCell<Option<draw::Progress>>,
    waiting: RefCell<Option<glib::SourceId>>,
    /// Wakes the window when the background part has news.
    watching: RefCell<Option<(RawFd, glib::SourceId)>>,
}

impl Window {
    /// DEMO: `taps` goes straight to a screen, such as "page:settings;remove:laptop".
    fn open(gtk_app: &gtk::Application, app: App, taps: &str) -> Rc<Window> {
        let vertical = || gtk::Box::new(gtk::Orientation::Vertical, 0);
        let body = gtk::ScrolledWindow::builder().hscrollbar_policy(gtk::PolicyType::Never).vexpand(true).build();
        body.set_overlay_scrolling(false);
        let (main, tabs, page, foot) = (vertical(), vertical(), vertical(), vertical());
        body.set_child(Some(&page));
        main.append(&tabs);
        main.append(&body);
        main.append(&foot);
        let over = gtk::Overlay::builder().child(&main).build();
        // Sway draws the title bar itself.
        let framed = std::env::var_os("SWAYSOCK").is_none();
        let window = gtk::ApplicationWindow::builder()
            .application(gtk_app)
            .title("File-drop")
            .default_width(960)
            .default_height(800)
            .decorated(framed)
            .child(&over)
            .build();
        let this = Rc::new(Window {
            app: RefCell::new(app),
            started: Instant::now(),
            window,
            tabs,
            body,
            page,
            foot,
            main,
            over,
            veil: RefCell::default(),
            shown: RefCell::default(),
            drawn: RefCell::default(),
            to_draw: Cell::default(),
            drawing: Cell::default(),
            back_to: RefCell::default(),
            progress: RefCell::default(),
            waiting: RefCell::default(),
            watching: RefCell::default(),
        });
        let keys = gtk::EventControllerKey::new();
        let for_keys = this.clone();
        keys.connect_key_pressed(move |_, key, _, _| {
            if key == gdk::Key::Escape && for_keys.veil.borrow().is_some() {
                for_keys.change(|app| app.tap("leave"));
                return glib::Propagation::Stop;
            }
            glib::Propagation::Proceed
        });
        this.window.add_controller(keys);
        for act in taps.split(';') {
            match act.split_once('=') {
                Some((id, text)) => this.app.borrow_mut().typing(id, text),
                None if act.starts_with("wait") => {
                    std::thread::sleep(Duration::from_millis(act[4..].parse().unwrap_or(0)))
                }
                None => this.app.borrow_mut().tap(act),
            }
            this.app.borrow_mut().at(this.started.elapsed());
        }
        this.show();
        this.window.present();
        this
    }

    /// Changes something, and shows the result.
    fn change(self: &Rc<Self>, what: impl FnOnce(&mut App)) {
        {
            let mut app = self.app.borrow_mut();
            app.at(self.started.elapsed());
            what(&mut app);
        }
        self.show();
    }

    /// Hears what is being typed, without drawing the field again.
    fn typing(&self, id: &str, text: &str) {
        let mut app = self.app.borrow_mut();
        app.typing(id, text);
        self.shown.replace(Some(app.screen()));
    }

    /// Someone left a field. What is in it counts, but a button that is being pressed goes first.
    fn left_field(self: &Rc<Self>) {
        // The old field goes away when the page is drawn again. Nobody left it.
        if self.drawing.get() {
            return;
        }
        let this = Rc::downgrade(self);
        glib::timeout_add_local(Duration::from_millis(50), move || {
            let Some(this) = this.upgrade() else { return glib::ControlFlow::Break };
            let pointer = gdk::Display::default().and_then(|d| d.default_seat()).and_then(|seat| seat.pointer());
            if pointer.is_some_and(|p| p.modifier_state().contains(gdk::ModifierType::BUTTON1_MASK)) {
                return glib::ControlFlow::Continue;
            }
            this.change(App::enter);
            glib::ControlFlow::Break
        });
    }

    fn show(self: &Rc<Self>) {
        self.watch();
        let screen = self.app.borrow().screen();
        let before = self.shown.replace(Some(screen.clone()));
        if before.as_ref() != Some(&screen) {
            match (before, screen.progress(), &*self.progress.borrow()) {
                (Some(before), Some((full, amount)), Some(shown)) if before.resting() == screen.resting() => {
                    shown.set(full, amount);
                }
                _ if self.to_draw.replace(true) => {}
                _ => {
                    let this = self.clone();
                    // Not now: a button must not go away while it is being pressed.
                    glib::idle_add_local_once(move || {
                        this.to_draw.set(false);
                        this.drawing.set(true);
                        this.draw();
                        this.drawing.set(false);
                    });
                }
            }
        }
        if let Some(old) = self.waiting.take() {
            old.remove();
        }
        if let Some(next) = self.app.borrow().next() {
            let this = self.clone();
            let wait = next.saturating_sub(self.started.elapsed()).max(Duration::from_millis(1));
            let id = glib::timeout_add_local_once(wait, move || {
                this.waiting.take();
                this.change(|_| ());
            });
            self.waiting.replace(Some(id));
        }
    }

    /// Hears from an engine that is elsewhere.
    fn watch(self: &Rc<Self>) {
        let now = self.app.borrow().watch();
        if self.watching.borrow().as_ref().map(|(fd, _)| *fd) == now {
            return;
        }
        if let Some((_, old)) = self.watching.take() {
            old.remove();
        }
        let Some(fd) = now else { return };
        let this = Rc::downgrade(self);
        let id = glib::unix_fd_add_local(fd, glib::IOCondition::IN | glib::IOCondition::HUP, move |_, _| {
            let Some(this) = this.upgrade() else { return glib::ControlFlow::Break };
            this.change(|_| ());
            glib::ControlFlow::Continue
        });
        self.watching.replace(Some((fd, id)));
    }

    fn draw(self: &Rc<Self>) {
        let Some(screen) = self.shown.borrow().clone() else { return };
        let before = self.drawn.replace(Some(screen.clone()));
        let mut focus = gtk::prelude::GtkWindowExt::focus(&self.window);
        let typed_at = focus.as_ref().and_then(|w| w.downcast_ref::<gtk::Text>()).map(|t| t.position());
        if typed_at.is_some() {
            focus = focus.and_then(|text| text.parent()); // The field around the text has the name.
        }
        let mut focus = focus.map(|w| w.widget_name());
        let tabs = |s: &Screen| s.tabs.iter().position(|t| t.solid);
        let title = |s: &Screen| s.dialog.as_ref().map(|d| d.title.clone());
        let same_page = before.as_ref().is_some_and(|b| tabs(b) == tabs(&screen));
        let old_title = before.as_ref().and_then(title);

        draw::empty(&self.tabs);
        self.tabs.append(&draw::tabs(self, &screen.tabs));
        let (body, progress) = draw::body(self, &screen);
        self.progress.replace(progress);
        draw::empty(&self.page);
        self.page.append(&body);
        draw::empty(&self.foot);
        if let Some((about, buttons)) = &screen.foot {
            self.foot.append(&draw::foot(self, about, buttons));
        }
        if !same_page {
            self.body.vadjustment().set_value(0.0);
        }

        if let Some(old) = self.veil.take() {
            self.over.remove_overlay(&old);
        }
        self.main.set_can_focus(screen.dialog.is_none());
        if let Some(dialog) = &screen.dialog {
            let (veil, first) = draw::dialog(self, dialog);
            self.over.add_overlay(&veil);
            self.veil.replace(Some(veil));
            if old_title.is_none() {
                self.back_to.replace(focus.take());
            }
            if old_title != title(&screen) {
                first.grab_focus();
                return;
            }
        } else if old_title.is_some() {
            focus = self.back_to.take();
        }
        let top: gtk::Widget = self.veil.borrow().clone().unwrap_or_else(|| self.main.clone().upcast());
        let Some(widget) = focus.filter(|n| !n.is_empty()).and_then(|n| draw::named(&top, &n)) else { return };
        match (widget.downcast_ref::<gtk::Entry>(), typed_at) {
            (Some(entry), Some(at)) => {
                entry.grab_focus_without_selecting();
                entry.set_position(at);
            }
            _ => _ = widget.grab_focus(),
        }
    }
}
