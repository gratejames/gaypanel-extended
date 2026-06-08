use std::process::Command;
use std::process::Stdio;

use adw::prelude::*;
use adw::subclass::prelude::*;
use glib::Properties;
use gtk::CompositeTemplate;
use gtk::glib;
use gtk4_layer_shell::{Edge, Layer, LayerShell};
use std::cell::RefCell;

mod imp {

    use gtk::glib::clone;

    use super::*;

    #[derive(Debug, Default, Properties, CompositeTemplate)]
    #[template(file = "resources/ui/widgets/command_button.blp")]
    #[properties(wrapper_type = super::CommandButton)]
    pub struct CommandButton {
        #[property(get, set)]
        pub command: RefCell<String>,
        #[property(get, set)]
        pub confirm: RefCell<bool>,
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
                let is_confirm = this.property::<bool>("confirm");
                if is_confirm {
                    let window = adw::Window::new();
                    let dialog = adw::AlertDialog::new(
                        Some("Run command..."),
                        Some(&format!("Really run the command \"{command}\"?")),
                    );
                    // init dialog
                    dialog.add_responses(&[("cancel", "_Cancel"), ("run", "_Run")]);
                    dialog.set_default_response(Some("cancel"));
                    dialog.set_close_response("cancel");
                    dialog.connect_response(
                        Some("cancel"),
                        clone!(
                            #[strong]
                            window,
                            move |_, _| {
                                window.close();
                            }
                        ),
                    );
                    dialog.connect_response(
                        Some("run"),
                        clone!(
                            #[strong]
                            window,
                            move |_, _| {
                                run(&command);
                                window.close();
                            }
                        ),
                    );
                    // init ocntainer window
                    window.add_css_class("dialog-container");
                    window.init_layer_shell();
                    window.set_layer(Layer::Top);
                    window.set_anchor(Edge::Left, true);
                    window.set_anchor(Edge::Right, true);
                    window.set_anchor(Edge::Top, true);
                    window.set_anchor(Edge::Bottom, true);
                    // present
                    window.present();
                    adw::prelude::AdwDialogExt::present(&dialog, Some(&window));
                } else {
                    run(&command);
                }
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

/// Runs a command string in a Bash shell.
fn run(command: &str) {
    Command::new("bash")
        .arg("-c")
        .arg(command)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .spawn()
        .unwrap();
}
