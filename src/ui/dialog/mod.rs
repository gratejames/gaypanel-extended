use adw::subclass::prelude::*;
use adw::{BottomSheet, Dialog, prelude::*};
use gtk::{Align, Widget, glib};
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
        #[property(get, set)]
        pub(super) force_sheet: RefCell<bool>,

        pub(super) fading: RefCell<TimedAnimation>,
        // Much like adw::Dialog, ShellDialog holds two kinds of internal sheets.
        // ShellDialog *also* holds a window which the sheets present to.
        pub(super) window: OnceCell<adw::Window>,
        pub(super) bottom_sheet: OnceCell<BottomSheet>,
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
            // Set up sheets
            self.bottom_sheet
                .set(
                    BottomSheet::builder()
                        .show_drag_handle(false)
                        .full_width(false)
                        .build(),
                )
                .unwrap();
            let this = self.obj().clone();
            self.bottom_sheet
                .get()
                .unwrap()
                .connect_open_notify(move |bs| {
                    if !bs.is_open() {
                        this.close();
                    }
                });
            // Set up breakpoints
            // let bp = adw::Breakpoint::new(BreakpointCondition::new_length(
            //     adw::BreakpointConditionLengthType::MaxWidth,
            //     600., // TODO: hard coded...
            //     adw::LengthUnit::Sp,
            // ));
            // bp.add_setter(&self.obj().clone(), "force-sheet", Some(&true.into()));
            // window.add_breakpoint(bp);
            // self.obj().connect_force_sheet_notify(|_| println!("wah??"));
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
        println!("{}", self.force_sheet());
        if self.content_width() > window.width() {
            self.sheet(&content, &window);
        } else {
            self.float(&content, &window, position);
        }
        // Plays a fade in animation
        self.imp().fading.borrow().set_reverse(false);
        self.imp().fading.borrow().play();
    }

    pub fn close(&self) {
        let fading = self.imp().fading.borrow();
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
    fn sheet(&self, content: &gtk::Widget, window: &adw::Window) {
        let sheet = self.imp().bottom_sheet.get().unwrap().clone();
        window.set_content(Some(&sheet));
        sheet.set_sheet(Some(content));
        content.set_width_request(self.content_width());
        content.set_height_request(self.content_width());
        sheet.set_open(true);
    }

    /// Creates a floating sheet and uses that to present the content
    fn float(&self, content: &gtk::Widget, window: &adw::Window, position: Position) {
        /*
        let child = Dialog::builder()
            .child(content)
            .presentation_mode(adw::DialogPresentationMode::Floating)
            .content_width(self.content_width())
            .content_height(self.content_height())
            .build();
        let this = self.clone();
        child.present(Some(window));
        child.connect_closed(move |_| {
            this.close();
        });*/
    }
}
