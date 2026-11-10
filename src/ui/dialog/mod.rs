use adw::subclass::prelude::*;
use adw::{BottomSheet, prelude::*};
use gtk::{Align, Widget, glib};
use gtk4_layer_shell::{Edge, Layer, LayerShell};

mod dialog_bin;
mod floating_sheet;

mod imp {

    use std::cell::{OnceCell, RefCell};

    use adw::{CallbackAnimationTarget, TimedAnimation};
    use gtk::{
        Widget,
        glib::{Propagation, clone, property::PropertySet},
    };
    use spikeadw::revealer::{Revealer, TransitionType};

    use crate::ui::dialog::{dialog_bin::DialogBin, floating_sheet::FloatingSheet};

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

        pub(super) fading: RefCell<TimedAnimation>,
        // Much like adw::Dialog, ShellDialog holds two kinds of internal sheets.
        // ShellDialog *also* holds a window which the sheets present to.
        pub(super) window: OnceCell<adw::Window>, // <- Layer shell window to act as a cover
        pub(super) bin: OnceCell<DialogBin>,      // <- All content goes here
        pub(super) bottom_sheet: OnceCell<BottomSheet>,
        pub(super) floating_sheet: OnceCell<FloatingSheet>,
        pub(super) fs_revealer: OnceCell<Revealer>,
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
            // Create and initialise a fullscreen layer shell window.
            // It should take up only the rDemaining space on the screen not occupied by a panel.
            let window = adw::Window::new();
            window.add_css_class("dialog-container");
            window.add_css_class("no-dim");
            window.init_layer_shell();
            window.set_layer(Layer::Overlay);
            window.set_keyboard_mode(gtk4_layer_shell::KeyboardMode::Exclusive);
            window.auto_exclusive_zone_enable();
            window.set_opacity(0.);
            window.connect_close_request(clone!(
                #[strong(rename_to=this)]
                self.obj(),
                move |_| {
                    this.close();
                    Propagation::Stop
                }
            ));
            for edge in [Edge::Left, Edge::Right, Edge::Top, Edge::Bottom] {
                window.set_anchor(edge, true);
            }
            self.window.set(window.clone()).unwrap();
            // Set up sheets
            let bs = BottomSheet::builder()
                .show_drag_handle(false)
                .full_width(true)
                .build();
            let fs = FloatingSheet::new();
            let fs_revealer = Revealer::new();
            fs_revealer.set_reveals_child(false);
            fs_revealer.set_transitions_in(&[
                TransitionType::Crossfade(200),
                TransitionType::SlideUp(200),
            ]);
            fs_revealer.set_transitions_out(&[
                TransitionType::Crossfade(200),
                TransitionType::SlideDown(200),
            ]);
            fs_revealer.set_child(&fs);
            bs.connect_open_notify(clone!(
                #[strong(rename_to=this)]
                self.obj(),
                move |bs| {
                    if !bs.is_open() {
                        this.close();
                    }
                }
            ));
            self.bottom_sheet.set(bs).unwrap();
            self.floating_sheet.set(fs).unwrap();
            self.fs_revealer.set(fs_revealer).unwrap();
            // Set up bins
            let bin = DialogBin::new();
            window.set_content(Some(&bin));
            self.bin.set(bin).unwrap();
            // Set up fade in/out animation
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
                #[strong(rename_to=this)]
                self.obj(),
                move |a| {
                    if a.is_reverse() {
                        this.force_close()
                    }
                }
            ));
            self.fading.set(animation);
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
        content.unparent();
        // Presents a dialog or a sheet depending on the available window size
        let this = self.clone();
        self.imp().bin.get().unwrap().with_size(move |bin| {
            if this.content_width() + 100 >= bin.width() {
                this.sheet(&content);
            } else {
                this.float(&content, position.clone());
            }
        });
        // Plays a fade in animation
        self.imp().fading.borrow().set_reverse(false);
        self.imp().fading.borrow().play();
    }

    pub fn close(&self) {
        let fading = self.imp().fading.borrow();
        self.imp()
            .fs_revealer
            .get()
            .unwrap()
            .set_reveals_child(false);
        fading.set_reverse(true);
        fading.play();
    }

    pub fn force_close(&self) {
        self.window().set_opacity(0.);
        self.window().set_visible(false);
        if let Some(content) = self.content() {
            content.unparent();
        }
        self.reset();
    }

    fn reset(&self) {
        let bs = self.imp().bottom_sheet.get().unwrap();
        bs.set_open(false);
        bs.set_sheet(Widget::NONE);
    }

    fn window(&self) -> adw::Window {
        self.imp()
            .window
            .get()
            .expect("ShellDialog window retrieved before being initialized")
            .clone()
    }

    /// Creates an inner bottom sheet widget to present and reparents the content widget to it
    fn sheet(&self, content: &gtk::Widget) {
        let sheet = self.imp().bottom_sheet.get().unwrap().clone();
        self.imp().bin.get().unwrap().set_content(&sheet);
        content.set_width_request(0);
        content.set_height_request(self.content_height());
        sheet.set_sheet(Some(content));
        sheet.set_open(true);
    }

    /// Creates a floating sheet and uses that to present the content
    fn float(&self, content: &gtk::Widget, position: Position) {
        let sheet = self.imp().floating_sheet.get().unwrap().clone();
        let rv = self.imp().fs_revealer.get().unwrap().clone();
        match position {
            Position::Align(h, v) => {
                sheet.set_halign(h);
                sheet.set_valign(v);
            }
            _ => (),
        }
        self.imp().bin.get().unwrap().set_content(&rv);
        content.set_width_request(self.content_width());
        content.set_height_request(self.content_height());
        sheet.set_content(content);
        rv.set_reveals_child(true);
    }
}
