use adw::prelude::*;
use adw::subclass::prelude::*;
use glib::Properties;
use gtk::glib;
use gtk::{CompositeTemplate, TemplateChild, gio};
use std::process::Command;

const UPDATE_FREQ: u32 = 1; // Every second. Cause it's... a clock...

mod imp {
    use crate::system;

    use super::*;

    #[derive(Debug, Default, Properties, CompositeTemplate)]
    #[template(file = "resources/ui/widgets/controls.blp")]
    #[properties(wrapper_type = super::SystemControlsWidget)]
    pub struct SystemControlsWidget {
        #[template_child]
        pub indicator_bat: TemplateChild<gtk::Box>,
        #[template_child]
        pub indicator_volume: TemplateChild<gtk::Image>,
        #[template_child]
        pub indicator_mic: TemplateChild<gtk::Image>,
        #[template_child]
        pub indicator_bluetooth: TemplateChild<gtk::Image>,
    }

    impl SystemControlsWidget {
        fn update(
            indicator_bat: &gtk::Box,
            indicator_volume: &gtk::Image,
            indicator_mic: &gtk::Image,
            indicator_bluetooth: &gtk::Image,
        ) {
            // Battery
            if let Some(battery) = system::get_battery() {
                indicator_bat.set_visible(true);
                // Icon
                let mut icon = format!("battery-level-{}0", (battery.charge / 10.).round())
                    .replace("level-100", "full");
                if battery.is_charging {
                    icon += "-charging";
                }
                indicator_bat
                    .first_child()
                    .unwrap()
                    .dynamic_cast_ref::<gtk::Image>()
                    .unwrap()
                    .set_icon_name(Some(&icon));
                // Label
                indicator_bat
                    .last_child()
                    .unwrap()
                    .dynamic_cast_ref::<gtk::Label>()
                    .unwrap()
                    .set_label(&format!("{}%", battery.charge));
            } else {
                indicator_bat.set_visible(false);
            }

            // Sound
            let volume = system::get_volume();
            indicator_volume.set_icon_name(Some(if volume.0.volume == 0. || volume.0.muted {
                "audio-volume-muted"
            } else if volume.0.volume <= 0.3 {
                "audio-volume-low"
            } else if volume.0.volume <= 0.6 {
                "audio-volume-medium"
            } else if volume.0.volume <= 1.0 {
                "audio-volume-high"
            } else {
                "audio-volume-overamplified"
            }));
            // TODO hide if mic is not in use
            if let Some(mic) = volume.1 {
                indicator_mic.set_visible(true);
                indicator_mic.set_icon_name(Some(if mic.volume == 0. || mic.muted {
                    "microphone-disabled"
                } else if mic.volume <= 0.3 {
                    "microphone-sensitivity-low"
                } else if mic.volume <= 0.6 {
                    "microphone-sensitivity-medium"
                } else {
                    "microphone-sensitivity-high"
                }));
            } else {
                indicator_mic.set_visible(false);
            }

            // Bluetooth
            indicator_bluetooth.set_visible(system::get_bluetooth());
        }
    }

    #[glib::object_subclass]
    impl ObjectSubclass for SystemControlsWidget {
        const NAME: &'static str = "SystemControlsWidget";
        type Type = super::SystemControlsWidget;
        type ParentType = gtk::Button;

        fn class_init(klass: &mut Self::Class) {
            Self::bind_template(klass);
        }

        fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
            obj.init_template();
        }
    }

    #[glib::derived_properties]
    impl ObjectImpl for SystemControlsWidget {
        fn constructed(&self) {
            let indicator_bat = self.indicator_bat.clone();
            let indicator_volume = self.indicator_volume.clone();
            let indicator_mic = self.indicator_mic.clone();
            let indicator_bluetooth = self.indicator_bluetooth.clone();
            SystemControlsWidget::update(
                &indicator_bat,
                &indicator_volume,
                &indicator_mic,
                &indicator_bluetooth,
            );
            glib::timeout_add_seconds_local(UPDATE_FREQ, move || {
                SystemControlsWidget::update(
                    &indicator_bat,
                    &indicator_volume,
                    &indicator_mic,
                    &indicator_bluetooth,
                );
                // Update here
                glib::ControlFlow::Continue
            });
        }

        fn dispatch_properties_changed(&self, p: &[glib::ParamSpec]) {
            for s in p {
                if s.name() == "format" {
                    // ???
                }
            }
        }
    }
    impl WidgetImpl for SystemControlsWidget {}
    impl ButtonImpl for SystemControlsWidget {}
}

glib::wrapper! {
    pub struct SystemControlsWidget(ObjectSubclass<imp::SystemControlsWidget>)
        @extends gtk::Button, gtk::Widget,
        @implements gio::ActionMap, gio::ActionGroup, gtk::ConstraintTarget, gtk::Accessible, gtk::Buildable, gtk::Native, gtk::Root, gtk::Actionable;
}

impl SystemControlsWidget {
    pub fn new() -> Self {
        glib::Object::builder::<Self>().build()
    }
}
