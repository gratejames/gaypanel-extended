use std::sync::{Arc, Mutex};

use adw::prelude::*;
use adw::subclass::prelude::*;
use glib::Properties;
use gtk::{
    Align, BinLayout, Overflow, Widget,
    glib::subclass::Signal,
    glib::{
        self,
        object::{Cast, IsA},
    },
};

mod imp {

    use std::{cell::RefCell, sync::OnceLock};

    use super::*;

    #[derive(Debug, Default, Properties)]
    #[properties(wrapper_type = super::FloatingSheet)]
    pub struct FloatingSheet {
        pub(super) content: RefCell<Option<Widget>>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for FloatingSheet {
        const NAME: &'static str = "ShellFloatingSheet";
        type Type = super::FloatingSheet;
        type ParentType = gtk::Widget;

        fn class_init(klass: &mut Self::Class) {
            klass.set_css_name("floating-sheet");
        }
    }

    #[glib::derived_properties]
    impl ObjectImpl for FloatingSheet {
        fn signals() -> &'static [Signal] {
            static SIGNALS: OnceLock<Vec<Signal>> = OnceLock::new();
            SIGNALS.get_or_init(|| vec![Signal::builder("resized").build()])
        }
        fn constructed(&self) {
            self.parent_constructed();
            {
                let obj = self.obj();
                obj.set_overflow(Overflow::Hidden);
                obj.set_layout_manager(Some(BinLayout::new()));
                obj.add_css_class("shell");
                obj.set_halign(Align::Start);
                obj.set_valign(Align::Start);
            }
        }
    }
    impl WidgetImpl for FloatingSheet {}
}

glib::wrapper! {
pub struct FloatingSheet(ObjectSubclass<imp::FloatingSheet>)
    @extends gtk::Widget,
    @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl FloatingSheet {
    pub fn new() -> Self {
        glib::Object::builder::<Self>().build()
    }

    pub fn set_content(&self, content: &impl IsA<gtk::Widget>) {
        if let Some(old) = self.imp().content.replace(Some(content.clone().upcast())) {
            old.unparent();
        }
        content.set_parent(self);
    }
}
