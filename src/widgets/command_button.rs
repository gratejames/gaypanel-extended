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

    use std::time::Duration;

    use adw::{CallbackAnimationTarget, TimedAnimation};
    use gtk::glib::{clone, closure_local};
    use spikeadw::revealer::{self, TransitionType};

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
                        Some("Run Command"),
                        Some("Really run the following shell command?"),
                    );
                    // Close parent popover if it exists
                    let _ = this.activate_action("popover.close", None);
                    // fading
                    let animation = TimedAnimation::new(
                        &window,
                        0.0,
                        1.0,
                        200,
                        CallbackAnimationTarget::new(clone!(
                            #[strong]
                            window,
                            move |w| {
                                window.set_opacity(w);
                            }
                        )),
                    );
                    animation.connect_done(clone!(
                        #[strong]
                        window,
                        move |a| {
                            if a.is_reverse() {
                                window.close()
                            }
                        }
                    ));
                    // init dialog
                    dialog.add_responses(&[("cancel", "_Cancel"), ("run", "_Run")]);
                    dialog.set_default_response(Some("cancel"));
                    dialog.set_response_appearance("run", adw::ResponseAppearance::Destructive);
                    dialog.set_close_response("cancel");
                    dialog.set_extra_child(Some(
                        &adw::Bin::builder()
                            .child(
                                &gtk::Label::builder()
                                    .label(&command)
                                    .css_classes(["monospace".to_string()])
                                    .wrap(true)
                                    .build(),
                            )
                            .css_classes(["card".to_string()])
                            .build(),
                    ));
                    dialog.connect_response(Some("run"), move |_, _| {
                        run(&command);
                    });
                    dialog.connect_closed(clone!(
                        #[strong]
                        animation,
                        move |_| {
                            animation.set_reverse(true);
                            animation.play();
                        }
                    ));
                    // init container window
                    window.add_css_class("dialog-container");
                    window.init_layer_shell();
                    window.set_layer(Layer::Overlay);
                    window.set_keyboard_mode(gtk4_layer_shell::KeyboardMode::Exclusive);
                    window.set_exclusive_zone(-10);
                    for edge in [Edge::Left, Edge::Right, Edge::Top, Edge::Bottom] {
                        window.set_anchor(edge, true);
                    }
                    // present
                    window.set_opacity(0.);
                    window.present();
                    animation.play();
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
        .unwrap()
        .wait()
        .unwrap();
}
