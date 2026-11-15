use adw::prelude::*;
use adw::subclass::prelude::*;
use chrono::prelude::*;
use glib::Properties;
use gtk::glib;
use gtk::{CompositeTemplate, gio};

const UPDATE_FREQ: u32 = 1; // Every second. Cause it's... a clock...

mod imp {
    use std::cell::RefCell;

    use gtk::{Align, glib::clone};

    use crate::{
        setup_css,
        ui::dialog::{self, ShellDialog},
    };

    use super::*;

    #[derive(Debug, Default, Properties, CompositeTemplate)]
    #[template(file = "resources/ui/widgets/clock.blp")]
    #[properties(wrapper_type = super::ClockWidget)]
    pub struct ClockWidget {
        #[property(get, set)]
        pub format: RefCell<String>,
        #[property(get, set)]
        pub popover: RefCell<ShellDialog>,
        #[template_child]
        pub calendar: TemplateChild<gtk::Calendar>,
        #[template_child]
        pub button: TemplateChild<gtk::Button>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for ClockWidget {
        const NAME: &'static str = "ClockWidget";
        type Type = super::ClockWidget;
        type ParentType = gtk::Box;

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
            glib::timeout_add_seconds_local(
                UPDATE_FREQ,
                clone!(
                    #[strong(rename_to = obj)]
                    self.obj(),
                    #[strong(rename_to = clock)]
                    self.button,
                    move || {
                        clock.set_label(&format!(
                            "{}",
                            Local::now().format(&obj.property::<String>("format"))
                        )); // Update in interval
                        glib::ControlFlow::Continue
                    }
                ),
            );
            // Set up popover
            let dialog = self.popover.borrow().clone();
            self.button.connect_clicked(move |_| {
                dialog.toggle(dialog::Position::Align(Align::End, Align::Start));
            });
            // Tweak calendar widget
            let calendar = self.calendar.clone();
            self.popover.borrow().connect_show(move |_| {
                if let Some(grid) = calendar.last_child().and_downcast_ref::<gtk::Grid>() {
                    // Iterate through children...
                    let mut child_opt = grid.first_child();
                    while let Some(child) = child_opt {
                        child_opt = child.next_sibling();
                        // Truncate day-name to 1 char
                        if let Some(child) = child.downcast_ref::<gtk::Label>()
                            && child.has_css_class("day-name")
                        {
                            child.set_label(&child.label()[..1])
                        }
                    }
                }
            });
        }

        fn dispatch_properties_changed(&self, p: &[glib::ParamSpec]) {
            for s in p {
                if s.name() == "format" {
                    self.button.set_label(&format!(
                        "{}",
                        Local::now().format(&self.obj().property::<String>("format"))
                    ));
                }
                if s.name() == "css-classes" {
                    setup_css!(self);
                }
            }
        }
    }
    impl WidgetImpl for ClockWidget {}
    impl BoxImpl for ClockWidget {}
}

glib::wrapper! {
    pub struct ClockWidget(ObjectSubclass<imp::ClockWidget>)
        @extends gtk::Box, gtk::Widget,
        @implements gio::ActionMap, gio::ActionGroup, gtk::ConstraintTarget, gtk::Accessible, gtk::Buildable, gtk::Native, gtk::Root, gtk::Actionable;
}

impl ClockWidget {
    pub fn new() -> Self {
        glib::Object::builder::<Self>().build()
    }
}
