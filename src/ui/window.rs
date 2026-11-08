use std::path::PathBuf;
use std::process::Command;

use super::*;

use adw::Application;
use adw::subclass::application_window::AdwApplicationWindowImpl;
use glib::Properties;
use gtk::glib::{self};
use gtk::{CompositeTemplate, gio};
use gtk4_layer_shell::{Edge, Layer, LayerShell};

mod imp {
    use std::cell::RefCell;

    use super::*;

    #[derive(Debug, Default, Properties, CompositeTemplate)]
    #[template(file = "resources/ui/panel.blp")]
    #[properties(wrapper_type = super::GayPanel)]
    pub struct GayPanel {
        #[property(get, set)]
        pub anchor_direction: RefCell<String>,
        #[property(get, set)]
        pub monitor: RefCell<String>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for GayPanel {
        const NAME: &'static str = "GayPanel";
        type Type = super::GayPanel;
        type ParentType = adw::ApplicationWindow;

        fn class_init(klass: &mut Self::Class) {
            spikeadw::static_types();
            dialog::ShellDialog::static_type();
            launcher::LauncherWidget::static_type();
            clock::ClockWidget::static_type();
            system::ControlCenter::static_type();
            command_button::CommandButton::static_type();
            workspaces::WorkspacesWidget::static_type();
            mpris::MprisWidget::static_type();
            tray::SystemTrayWidget::static_type();
            Self::bind_template(klass);
        }

        fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
            obj.init_template();
        }
    }

    #[glib::derived_properties]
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
        let window = glib::Object::builder::<Self>()
            .property("application", app)
            .build();
        GayPanel::init_layer_shell(&window);
        window
    }

    pub fn from_builder(app: &Application, file_path: PathBuf) -> Self {
        GayPanel::static_type();
        let template = {
            let compiler = Command::new("blueprint-compiler")
                .args(["compile", file_path.to_str().unwrap()])
                .output()
                .expect("Couldn't run blueprint");
            String::from_utf8(compiler.stdout).expect("blueprint-compiler failed unexpectedly")
        };
        let builder = gtk::Builder::from_string(&template);
        let window = builder
            .objects()
            .iter()
            .find(|obj| obj.is::<GayPanel>())
            .expect(&format!(
                "Couldn't find a panel in {}",
                file_path.to_str().unwrap()
            ))
            .clone()
            .downcast::<GayPanel>()
            .unwrap();
        window.set_property("application", app);
        GayPanel::init_layer_shell(&window);
        window
    }
    fn init_layer_shell(window: &GayPanel) {
        window.init_layer_shell();
        window.set_layer(Layer::Top);
        window.auto_exclusive_zone_enable();
        // Attach it to a given direction (TODO: maybe add left and right but idk how the hell i'm gonna make that work lmao)
        window.set_anchor(Edge::Left, true);
        window.set_anchor(Edge::Right, true);
        window.set_namespace(Some("panel"));
        match window.anchor_direction().as_str() {
            "top" => window.set_anchor(Edge::Top, true),
            "bottom" => window.set_anchor(Edge::Bottom, true),
            _ => (),
        }
    }
}
