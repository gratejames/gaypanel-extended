use adw::prelude::*;
use adw::subclass::prelude::*;
use glib::Properties;
use gtk::CompositeTemplate;
use gtk::glib;

mod imp {
    use std::{
        cell::RefCell,
        process::{Command, Stdio},
    };

    use super::*;

    #[derive(Debug, Default, Properties, CompositeTemplate)]
    #[template(file = "resources/ui/widgets/command_button.blp")]
    #[properties(wrapper_type = super::CommandButton)]
    pub struct CommandButton {
        #[property(get, set)]
        pub command: RefCell<String>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for CommandButton {
        const NAME: &'static str = "CommandButton";
        type Type = super::CommandButton;
        type ParentType = gtk::Button;

        fn class_init(klass: &mut Self::Class) {
            Self::bind_template(klass);
        }

        fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
            obj.init_template();
        }
    }

    #[glib::derived_properties]
    impl ObjectImpl for CommandButton {
        fn constructed(&self) {
            self.obj().connect_clicked(|this| {
                let command = this.property::<String>("command");
                Command::new("bash")
                    .arg("-c")
                    .arg(&command)
                    .stdin(Stdio::null())
                    .stdout(Stdio::null())
                    .spawn()
                    .unwrap();
            });
        }
    }
    impl WidgetImpl for CommandButton {}
    impl ButtonImpl for CommandButton {}
}

glib::wrapper! {
    pub struct CommandButton(ObjectSubclass<imp::CommandButton>)
        @extends gtk::Button, gtk::Widget,
        @implements gtk::Actionable, gtk::ConstraintTarget, gtk::Accessible, gtk::Buildable;
}

impl CommandButton {
    pub fn new() -> Self {
        glib::Object::builder::<Self>().build()
    }
}
