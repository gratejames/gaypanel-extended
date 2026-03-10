use adw::prelude::*;
use adw::subclass::prelude::*;
use chrono::prelude::*;
use glib::Properties;
use gtk::glib;
use gtk::{CompositeTemplate, gio};

const UPDATE_FREQ: u32 = 1; // Every second. Cause it's... a clock...

mod imp {
    use std::cell::RefCell;

    use super::*;

    #[derive(Debug, Default, Properties, CompositeTemplate)]
    #[template(file = "resources/ui/widgets/clock.blp")]
    #[properties(wrapper_type = super::ClockWidget)]
    pub struct ClockWidget {
        #[property(get, set)]
        pub format: RefCell<String>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for ClockWidget {
        const NAME: &'static str = "ClockWidget";
        type Type = super::ClockWidget;
        type ParentType = gtk::Button;

        fn class_init(klass: &mut Self::Class) {
            Self::bind_template(klass);
        }

        fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
            obj.init_template();
        }
    }

    #[glib::derived_properties]
    impl ObjectImpl for ClockWidget {
        fn constructed(&self) {
            let obj = self.obj().clone();
            glib::timeout_add_seconds_local(UPDATE_FREQ, move || {
                obj.set_label(&format!(
                    "{}",
                    Local::now().format(&obj.property::<String>("format"))
                )); // Update in interval
                glib::ControlFlow::Continue
            });
        }

        fn dispatch_properties_changed(&self, p: &[glib::ParamSpec]) {
            for s in p {
                if s.name() == "format" {
                    self.obj().set_label(&format!(
                        "{}",
                        Local::now().format(&self.obj().property::<String>("format"))
                    ));
                }
            }
        }
    }
    impl WidgetImpl for ClockWidget {}
    impl ButtonImpl for ClockWidget {}
}

glib::wrapper! {
    pub struct ClockWidget(ObjectSubclass<imp::ClockWidget>)
        @extends gtk::Button, gtk::Widget,
        @implements gio::ActionMap, gio::ActionGroup, gtk::ConstraintTarget, gtk::Accessible, gtk::Buildable, gtk::Native, gtk::Root, gtk::Actionable;
}

impl ClockWidget {
    pub fn new() -> Self {
        glib::Object::builder::<Self>().build()
    }
}
