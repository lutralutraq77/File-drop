//! Two ways to place things that GTK doesn't have.

use gtk::glib;
use gtk::prelude::*;
use gtk::subclass::prelude::*;
use gtk4 as gtk;
use std::cell::Cell;

const GAP: i32 = 14;

mod imp {
    use super::*;

    /// As many equal columns as fit, each at least `least` wide.
    #[derive(Default)]
    pub struct Columns {
        pub least: Cell<i32>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for Columns {
        const NAME: &'static str = "FileDropColumns";
        type Type = super::Columns;
        type ParentType = gtk::LayoutManager;
    }

    impl ObjectImpl for Columns {}

    impl LayoutManagerImpl for Columns {
        fn request_mode(&self, _: &gtk::Widget) -> gtk::SizeRequestMode {
            gtk::SizeRequestMode::HeightForWidth
        }

        fn measure(&self, inside: &gtk::Widget, way: gtk::Orientation, width: i32) -> (i32, i32, i32, i32) {
            if way == gtk::Orientation::Horizontal {
                let least = children(inside).map(|c| c.measure(way, -1).0).max().unwrap_or(0);
                return (least, least.max(self.least.get()), -1, -1);
            }
            let (each, rows) = self.rows(inside, if width < 0 { self.least.get() } else { width });
            let height = rows.iter().map(|row| tallest(row, each) + GAP).sum::<i32>() - GAP;
            (height.max(0), height.max(0), -1, -1)
        }

        fn allocate(&self, inside: &gtk::Widget, width: i32, _: i32, _: i32) {
            let (each, rows) = self.rows(inside, width);
            let mut y = 0;
            for row in rows {
                let height = tallest(&row, each);
                for (n, child) in row.iter().enumerate() {
                    child.size_allocate(&gtk::Allocation::new(n as i32 * (each + GAP), y, each, height), -1);
                }
                y += height + GAP;
            }
        }
    }

    impl Columns {
        /// How wide each column is, and what stands in each row.
        fn rows(&self, inside: &gtk::Widget, width: i32) -> (i32, Vec<Vec<gtk::Widget>>) {
            let columns = ((width + GAP) / (self.least.get() + GAP)).max(1);
            let all: Vec<_> = children(inside).collect();
            ((width + GAP) / columns - GAP, all.chunks(columns as usize).map(<[_]>::to_vec).collect())
        }
    }

    fn tallest(row: &[gtk::Widget], width: i32) -> i32 {
        row.iter().map(|c| c.measure(gtk::Orientation::Vertical, width).1).max().unwrap_or(0)
    }

    /// One child, never wider than `most`.
    #[derive(Default)]
    pub struct AtMost {
        pub most: Cell<i32>,
        pub middle: Cell<bool>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for AtMost {
        const NAME: &'static str = "FileDropAtMost";
        type Type = super::AtMost;
        type ParentType = gtk::LayoutManager;
    }

    impl ObjectImpl for AtMost {}

    impl LayoutManagerImpl for AtMost {
        fn request_mode(&self, _: &gtk::Widget) -> gtk::SizeRequestMode {
            gtk::SizeRequestMode::HeightForWidth
        }

        fn measure(&self, inside: &gtk::Widget, way: gtk::Orientation, other: i32) -> (i32, i32, i32, i32) {
            let Some(child) = inside.first_child() else { return (0, 0, -1, -1) };
            if way == gtk::Orientation::Horizontal {
                let (least, wish, _, _) = child.measure(way, -1);
                return (least, wish.min(self.most.get()).max(least), -1, -1);
            }
            let (least, wish, _, _) = child.measure(way, if other < 0 { other } else { other.min(self.most.get()) });
            // In the middle, it can be shorter and scroll.
            (if self.middle.get() { 0 } else { least }, wish, -1, -1)
        }

        fn allocate(&self, inside: &gtk::Widget, width: i32, height: i32, _: i32) {
            let Some(child) = inside.first_child() else { return };
            let wide = width.min(self.most.get());
            let (x, y, high) = if self.middle.get() {
                let high = child.measure(gtk::Orientation::Vertical, wide).1.min(height);
                ((width - wide) / 2, (height - high) / 2, high)
            } else {
                (0, 0, height)
            };
            child.size_allocate(&gtk::Allocation::new(x, y, wide, high), -1);
        }
    }

    fn children(inside: &gtk::Widget) -> impl Iterator<Item = gtk::Widget> {
        std::iter::successors(inside.first_child(), |c| c.next_sibling())
    }
}

glib::wrapper! {
    pub struct Columns(ObjectSubclass<imp::Columns>) @extends gtk::LayoutManager;
}

glib::wrapper! {
    pub struct AtMost(ObjectSubclass<imp::AtMost>) @extends gtk::LayoutManager;
}

/// A box with as many equal columns as fit.
pub fn columns(least: i32) -> gtk::Box {
    let layout: Columns = glib::Object::new();
    layout.imp().least.set(least);
    let inside = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    inside.set_layout_manager(Some(layout));
    inside
}

/// Keeps `child` from growing wider than `most`, on the left or in the middle of the window.
pub fn at_most(most: i32, middle: bool, child: &impl IsA<gtk::Widget>) -> gtk::Box {
    let layout: AtMost = glib::Object::new();
    layout.imp().most.set(most);
    layout.imp().middle.set(middle);
    let inside = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    inside.set_layout_manager(Some(layout));
    inside.append(child);
    inside
}
