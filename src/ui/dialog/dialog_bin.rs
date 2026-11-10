use std::sync::{Arc, Mutex};

use adw::prelude::*;
use adw::subclass::prelude::*;
use glib::Properties;
use gtk::{
    Align,
    glib::{
        self, closure_local,
        object::{Cast, IsA},
    },
    prelude::WidgetExt,
};

mod imp {

    use std::{cell::RefCell, sync::OnceLock};

    use gtk::{Align, Allocation, Widget, glib::subclass::Signal, prelude::WidgetExt};

    use super::*;

    #[derive(Debug, Default, Properties)]
    #[properties(wrapper_type = super::DialogBin)]
    pub struct DialogBin {
        pub(super) content: RefCell<Option<Widget>>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for DialogBin {
        const NAME: &'static str = "ShellDialogBin";
        type Type = super::DialogBin;
        type ParentType = gtk::Widget;
    }

    #[glib::derived_properties]
    impl ObjectImpl for DialogBin {
        fn signals() -> &'static [Signal] {
            static SIGNALS: OnceLock<Vec<Signal>> = OnceLock::new();
            SIGNALS.get_or_init(|| vec![Signal::builder("resized").build()])
        }
        fn constructed(&self) {
            self.parent_constructed();
            {
                let obj = self.obj();
                // obj.set_layout_manager(Some(BinLayout::new()));
                // obj.add_css_class("debug");
                obj.set_halign(Align::Fill);
                obj.set_valign(Align::Fill);
            }
        }
    }
    impl WidgetImpl for DialogBin {
        fn size_allocate(&self, width: i32, height: i32, baseline: i32) {
            self.obj().emit_by_name::<()>("resized", &[]);
            if let Some(content) = self.content.borrow().clone() {
                content.size_allocate(&Allocation::new(0, 0, width, height), baseline);
            }
            self.parent_size_allocate(width, height, baseline);
        }
    }
}

glib::wrapper! {
pub struct DialogBin(ObjectSubclass<imp::DialogBin>)
    @extends gtk::Widget,
    @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl DialogBin {
    pub fn new() -> Self {
        glib::Object::builder::<Self>().build()
    }

    pub fn set_content(&self, content: &impl IsA<gtk::Widget>) {
        if let Some(old) = self.imp().content.replace(Some(content.clone().upcast())) {
            old.unparent();
        }
        content.set_parent(self);
        content.set_halign(Align::Fill);
        content.set_valign(Align::Fill);
    }

    pub fn with_size<F>(&self, f: F)
    where
        F: Fn(&Self) + 'static,
    {
        if self.width() == 0 {
            let signal = Arc::new(Mutex::new(None));
            let inner = signal.clone();
            *signal.lock().unwrap() = Some(self.connect_closure(
                "resized",
                true,
                closure_local!(move |r: Self| {
                    f(&r);
                    r.disconnect(inner.lock().unwrap().take().unwrap());
                }),
            ));
        } else {
            f(self);
        }
    }
}
