use super::*;

// This file contains actions that can be run in any context. They're attached to the root widget, which is an adw::Application.

pub mod command {
    use std::process::Stdio;

    use adw::{CallbackAnimationTarget, TimedAnimation};

    use super::*;

    /// Runs a command. Only use this for commands you know are safe; otherwise use command.ask
    pub fn run(_: &Application, _: &SimpleAction, param: Option<&Variant>) {
        let command = param.unwrap().get::<String>().unwrap();
        run_inner(command);
    }

    /// Displays a popover asking the user to confirm running a command.
    pub fn ask(_: &Application, _: &SimpleAction, param: Option<&Variant>) {
        let command = param.unwrap().get::<String>().unwrap();
        let window = adw::Window::new();
        let dialog = adw::AlertDialog::new(
            Some("Run Command"),
            Some("Really run the following shell command?"),
        );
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
            run_inner(command.clone());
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
    }

    fn run_inner(command: String) {
        gtk::gio::spawn_blocking(move || {
            let result = std::process::Command::new("bash")
                .arg("-c")
                .arg(command.clone())
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .spawn()
                .unwrap()
                .wait();
            if let Err(e) = result {
                warn!(
                    "Command existed with status {}: {}",
                    e.raw_os_error().unwrap_or_default(),
                    command
                );
            }
        });
    }
}

pub mod launcher {
    use crate::ui::dialog::impls::launcher::Launcher;

    use super::*;

    pub fn open(app: &Application, _: &SimpleAction, _: Option<&Variant>) {
        let Some(launcher) = (unsafe { app.data::<Launcher>("launcher").map(|l| l.as_ref()) })
        else {
            warn!("app.launcher not found");
            return;
        };
        launcher.open();
    }
}
