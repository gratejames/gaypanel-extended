use crate::widgets::clock::ClockWidget;
use crate::widgets::controls::SystemControlsWidget;
use crate::widgets::niri_workspaces::NiriWorkspacesWidget;
use adw::prelude::*;
use adw::subclass::application_window::AdwApplicationWindowImpl;
use adw::subclass::prelude::*;
use glib::Properties;
use gtk::glib::{self};
use gtk::{Application, CompositeTemplate, gio};

mod imp {
    use super::*;

    #[derive(Debug, Default, Properties, CompositeTemplate)]
    #[template(file = "resources/ui/panel.blp")]
    #[properties(wrapper_type = super::GayPanel)]
    pub struct GayPanel;

    #[glib::object_subclass]
    impl ObjectSubclass for GayPanel {
        const NAME: &'static str = "GayPanel";
        type Type = super::GayPanel;
        type ParentType = adw::ApplicationWindow;

        fn class_init(klass: &mut Self::Class) {
            Self::bind_template(klass);
        }

        fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
            obj.init_template();
        }
    }

    impl ObjectImpl for GayPanel {}
    impl WidgetImpl for GayPanel {}
    impl WindowImpl for GayPanel {}
    impl ApplicationWindowImpl for GayPanel {}
    impl AdwApplicationWindowImpl for GayPanel {}
}

glib::wrapper! {
    pub struct GayPanel(ObjectSubclass<imp::GayPanel>)
        @extends adw::ApplicationWindow, gtk::Window, gtk::Widget,
        @implements gio::ActionMap, gio::ActionGroup, gtk::ConstraintTarget, gtk::Accessible, gtk::Buildable, gtk::Native, gtk::Root, gtk::ShortcutManager, gtk::ApplicationWindow;
}

impl GayPanel {
    pub fn new(app: &Application) -> Self {
        ClockWidget::new(); // FIXME guh??? why do i gotta do this
        SystemControlsWidget::new(); // FIXME guh??? why do i gotta do this
        NiriWorkspacesWidget::new(); // FIXME guh??? why do i gotta do this
        glib::Object::builder::<Self>()
            .property("application", app)
            .build()
    }
}
