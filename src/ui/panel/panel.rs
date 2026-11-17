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
    #[properties(wrapper_type = super::Panel)]
    pub struct Panel {
        #[property(get, set)]
        pub anchor_direction: RefCell<String>,
        #[property(get, set)]
        pub monitor: RefCell<String>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for Panel {
        const NAME: &'static str = "ShellPanel";
        type Type = super::Panel;
        type ParentType = adw::ApplicationWindow;

        fn class_init(klass: &mut Self::Class) {
            klass.set_css_name("panel");
            spikeadw::static_types();
            dialog::bind();
            widgets::bind();
            components::bind();
            Self::bind_template(klass);
        }

        fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
            obj.init_template();
        }
    }

    #[glib::derived_properties]
    impl ObjectImpl for Panel {}
    impl WidgetImpl for Panel {}
    impl WindowImpl for Panel {}
    impl ApplicationWindowImpl for Panel {}
    impl AdwApplicationWindowImpl for Panel {}
}

glib::wrapper! {
    pub struct Panel(ObjectSubclass<imp::Panel>)
        @extends adw::ApplicationWindow, gtk::Window, gtk::Widget,
        @implements gio::ActionMap, gio::ActionGroup, gtk::ConstraintTarget, gtk::Accessible, gtk::Buildable, gtk::Native, gtk::Root, gtk::ShortcutManager, gtk::ApplicationWindow;
}

impl Panel {
    pub fn new(app: &Application) -> Self {
        let window = glib::Object::builder::<Self>()
            .property("application", app)
            .build();
        Panel::init_layer_shell(&window);
        window
    }

    pub fn from_builder(app: &Application, file_path: PathBuf) -> Self {
        Panel::static_type();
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
            .find(|obj| obj.is::<Panel>())
            .expect(&format!(
                "Couldn't find a panel in {}",
                file_path.to_str().unwrap()
            ))
            .clone()
            .downcast::<Panel>()
            .unwrap();
        window.set_property("application", app);
        Panel::init_layer_shell(&window);
        window
    }
    fn init_layer_shell(window: &Panel) {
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
