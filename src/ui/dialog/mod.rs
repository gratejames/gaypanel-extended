use adw::prelude::*;
use adw::subclass::prelude::*;
use gtk::{Align, glib};
use gtk::{
    GestureClick, Widget,
    glib::{Propagation, clone},
};
use gtk4_layer_shell::{Edge, Layer, LayerShell};
use spikeadw::revealer::{Revealer, TransitionType};
use std::cell::{OnceCell, RefCell};

mod dialog_bin;
mod sheet;

use dialog_bin::DialogBin;

mod imp {

    use gtk::{EventControllerKey, gdk::Key, glib::object::ObjectRef};

    use super::*;

    #[derive(Default, glib::Properties)]
    #[properties(wrapper_type = super::ShellDialog)]
    pub struct ShellDialog {
        #[property(get, set)]
        pub content: RefCell<Option<Widget>>,
        #[property(get, set)]
        pub content_width: RefCell<i32>,
        #[property(get, set)]
        pub content_height: RefCell<i32>,

        pub(super) window: OnceCell<adw::ApplicationWindow>, // <- Layer shell window to act as a cover
        pub(super) bin: OnceCell<DialogBin>,                 // <- All content goes here
        pub(super) sheet: OnceCell<sheet::ShellSheet>,
        pub(super) revealer: OnceCell<Revealer>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for ShellDialog {
        const NAME: &'static str = "ShellDialog";
        type Type = super::ShellDialog;
        type ParentType = glib::Object;
    }

    #[glib::derived_properties]
    impl ObjectImpl for ShellDialog {
        fn constructed(&self) {
            self.parent_constructed();
            // Clicking outside the sheet, as well as hitting the escape key, should hide it.
            let click = GestureClick::new();
            let esc = EventControllerKey::new();
            click.set_propagation_phase(gtk::PropagationPhase::Target);
            click.connect_released(clone!(
                #[strong(rename_to=this)]
                self.obj(),
                move |_, _, _, _| {
                    this.close();
                }
            ));
            esc.connect_key_released(clone!(
                #[strong(rename_to=this)]
                self.obj(),
                move |_, key, _, _| {
                    if key == Key::Escape {
                        this.close();
                    }
                }
            ));
            // Create and initialise a fullscreen layer shell window.
            // It should take up only the remaining space on the screen not occupied by a panel.
            // Set up sheet/bin
            let sheet = sheet::ShellSheet::new();
            let rv = Revealer::new();
            let bin = DialogBin::new();
            rv.add_controller(click);
            rv.add_controller(esc);
            rv.set_reveals_child(false);
            rv.set_transitions_in(&[
                TransitionType::Crossfade(200),
                TransitionType::SlideDown(200),
            ]);
            rv.set_transitions_out(&[
                TransitionType::Crossfade(200),
                TransitionType::SlideDown(200),
            ]);
            rv.connect_child_revealed(clone!(
                #[strong(rename_to=this)]
                self.obj(),
                move |r| {
                    if !r.reveals_child() {
                        let window = this.imp().window.get().unwrap();
                        window.set_visible(false);
                    }
                }
            ));
            rv.set_child(&sheet);
            bin.set_content(&rv);
            self.sheet.set(sheet.clone()).unwrap();
            self.revealer.set(rv).unwrap();
            self.bin.set(bin).unwrap();
        }
    }

    impl Into<ObjectRef> for ShellDialog {
        fn into(self) -> ObjectRef {
            todo!()
        }
    }

    impl ShellDialog {}
}

glib::wrapper! {
    pub struct ShellDialog(ObjectSubclass<imp::ShellDialog>);
}

#[derive(Clone, Debug)]
pub enum Position {
    XY(i32, i32),
    Align(Align, Align),
}

impl Default for ShellDialog {
    fn default() -> Self {
        glib::Object::new()
    }
}

impl ShellDialog {
    /// Initialises a ShellDialog. Must be called. Without it, its inner window cannot be created.
    pub fn init(&self, app: &adw::Application) {
        println!("aaaa");
        self.init_window(app);
    }

    /// Toggles popping up/down a ShellDialog
    pub fn toggle(&self, position: Position) {
        if self.imp().revealer.get().unwrap().reveals_child() {
            self.close();
        } else {
            self.popup(position);
        }
    }

    pub fn popup(&self, position: Position) {
        let window = self.window();
        let Some(content) = self.content() else {
            return;
        };
        if window.is_visible() {
            println!("[warn] ShellDialog popup() called on an already open dialog");
            return;
        }
        // Unparents the content widget and opens the window
        self.close();
        window.present();
        // Presents a dialog or a sheet depending on the available window size
        let this = self.clone();
        self.imp().bin.get().unwrap().with_size(move |bin| {
            if this.content_width() + 100 >= bin.width() {
                this.show(&content, None);
            } else {
                this.show(&content, Some(position.clone()));
            }
        });
    }

    pub fn close(&self) {
        self.imp().revealer.get().unwrap().set_reveals_child(false);
    }

    pub fn force_close(&self) {
        self.window().set_visible(false);
    }

    pub fn connect_show<F>(&self, f: F)
    where
        F: Fn(&Self) + 'static,
    {
        let this = self.clone();
        self.imp()
            .revealer
            .get()
            .unwrap()
            .connect_child_revealed(move |r| {
                if r.reveals_child() {
                    f(&this);
                }
            });
    }

    fn window(&self) -> adw::ApplicationWindow {
        self.imp()
            .window
            .get()
            .expect("ShellDialog window retrieved before being initialized")
            .clone()
    }

    fn init_window(&self, app: &adw::Application) {
        println!(
            "initialised
            "
        );
        let window = adw::ApplicationWindow::new(app);
        window.add_css_class("dialog-container");
        window.add_css_class("no-dim");
        window.init_layer_shell();
        window.set_layer(Layer::Overlay);
        window.set_keyboard_mode(gtk4_layer_shell::KeyboardMode::Exclusive);
        window.auto_exclusive_zone_enable();
        window.connect_close_request(clone!(
            #[strong(rename_to=this)]
            self,
            move |_| {
                this.close();
                Propagation::Stop
            }
        ));
        for edge in [Edge::Left, Edge::Right, Edge::Top, Edge::Bottom] {
            window.set_anchor(edge, true);
        }
        window.set_content(Some(&self.imp().bin.get().unwrap().clone()));
        self.imp().window.set(window.clone()).unwrap();
    }

    /// Creates an inner bottom sheet widget to present and reparents the content widget to it
    fn show(&self, content: &gtk::Widget, position: Option<Position>) {
        let sheet = self.imp().sheet.get().unwrap().clone();
        let rv = self.imp().revealer.get().unwrap().clone();
        match position {
            Some(Position::Align(h, v)) => {
                sheet.set_halign(h);
                sheet.set_valign(v);
                content.set_width_request(self.content_width());
                sheet.set_css_classes(&["floating"]);
            }
            None => {
                sheet.set_halign(Align::Fill);
                sheet.set_valign(Align::End);
                content.set_width_request(0);
                sheet.set_css_classes(&["bottom"]);
            }
            _ => (),
        }
        content.set_height_request(self.content_height());
        sheet.set_content(content);
        rv.set_reveals_child(true);
    }
}
