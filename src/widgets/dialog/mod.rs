use adw::subclass::prelude::*;
use adw::{Dialog, prelude::*};
use gtk::glib;
use gtk4_layer_shell::{Edge, Layer, LayerShell};

mod imp {

    use std::cell::{OnceCell, RefCell};

    use adw::{CallbackAnimationTarget, TimedAnimation};
    use gtk::{
        Widget,
        glib::{clone, property::PropertySet},
    };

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

        pub(super) window: OnceCell<adw::Window>,
        pub(super) dialog: RefCell<Option<Widget>>,
        pub(super) fading: RefCell<TimedAnimation>,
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
            for edge in [Edge::Left, Edge::Right, Edge::Top, Edge::Bottom] {
                window.set_anchor(edge, true);
            }
            self.window.set(window.clone()).unwrap();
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

impl Default for ShellDialog {
    fn default() -> Self {
        glib::Object::new()
    }
}

impl ShellDialog {
    pub fn popup(&self) {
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
        // Creates an inner dialog widget to present
        // and reparents the content widget to it
        let child = Dialog::builder()
            .child(&content)
            .presentation_mode(adw::DialogPresentationMode::BottomSheet)
            .content_width(self.content_width())
            .content_height(self.content_height())
            .build();
        let this = self.clone();
        child.present(Some(&window));
        child.connect_closed(move |_| {
            this.close();
        });
        self.imp().dialog.replace(Some(child.clone().upcast()));
        // Plays a fade in animation
        self.imp().fading.borrow().set_reverse(false);
        self.imp().fading.borrow().play();
    }

    pub fn close(&self) {
        let fading = self.imp().fading.borrow();
        fading.set_reverse(true);
        fading.play();
        if let Some(child) = self.imp().dialog.borrow().and_downcast_ref::<Dialog>() {
            child.close();
        }
    }

    pub fn force_close(&self) {
        self.window().set_opacity(0.);
        self.window().set_visible(false);
        if let Some(content) = self.content() {
            content.unparent();
        }
        if let Some(child) = self.imp().dialog.take() {
            if let Some(cast) = child.downcast_ref::<Dialog>() {
                cast.close();
            }
            child.unparent();
            child.unrealize();
        }
    }

    fn window(&self) -> adw::Window {
        self.imp()
            .window
            .get()
            .expect("ShellDialog window retrieved before being initialized")
            .clone()
    }
}
