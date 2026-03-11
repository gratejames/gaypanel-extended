use adw::subclass::prelude::*;
use glib::Properties;
use gtk::glib;
use gtk::{CompositeTemplate, gio};

const UPDATE_FREQ: u32 = 1; // Every second. Cause it's... a clock...

mod imp {

    use super::*;

    #[derive(Debug, Default, Properties, CompositeTemplate)]
    #[template(file = "resources/ui/widgets/niri_workspaces.blp")]
    #[properties(wrapper_type = super::NiriWorkspacesWidget)]
    pub struct NiriWorkspacesWidget {
        #[template_child]
        pub test: TemplateChild<gtk::Label>,
    }

    impl NiriWorkspacesWidget {
        fn update_all(&self) {
            let mut socket =
                niri_ipc::socket::Socket::connect().expect("Not connected to a Niri session");
            let result = socket.send(niri_ipc::Request::Workspaces).unwrap().unwrap();
            if let niri_ipc::Response::Workspaces(mut workspaces) = result {
                workspaces.sort_by(|a, b| a.idx.cmp(&b.idx));
                let strings = workspaces
                    .iter()
                    .map(|w| {
                        let name = w.name.clone().unwrap_or(format!("{}", w.idx));
                        if w.is_active {
                            format!("[{}]", name)
                        } else {
                            name
                        }
                    })
                    .collect::<Vec<String>>()
                    .join(" ");
                self.test.set_label(&strings);
            }
        }

        // TODO: Maybe dynamically update individual indicators when things change? No idea how to do that without it being... on a timer... lol
        fn init_update_timer(&self) {
            let closure = {
                // yeah this is an inline clone!() :neofox_googly_woozy:
                let this = glib::clone::Downgrade::downgrade(&self);
                move || -> glib::ControlFlow {
                    let Some(this) = glib::clone::Upgrade::upgrade(&this) else {
                        glib::g_debug!(glib::CLONE_MACRO_LOG_DOMAIN, "Failed to upgrade `this`",);
                        return glib::ControlFlow::Continue;
                    };
                    this.update_all();
                    glib::ControlFlow::Continue
                }
            };
            glib::timeout_add_seconds_local(UPDATE_FREQ, closure);
        }
    }

    #[glib::object_subclass]
    impl ObjectSubclass for NiriWorkspacesWidget {
        const NAME: &'static str = "NiriWorkspacesWidget";
        type Type = super::NiriWorkspacesWidget;
        type ParentType = gtk::Button;

        fn class_init(klass: &mut Self::Class) {
            Self::bind_template(klass);
        }

        fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
            obj.init_template();
        }
    }

    #[glib::derived_properties]
    impl ObjectImpl for NiriWorkspacesWidget {
        fn constructed(&self) {
            self.update_all();
            self.init_update_timer();
        }

        fn dispatch_properties_changed(&self, p: &[glib::ParamSpec]) {
            for s in p {
                if s.name() == "format" {
                    // ???
                }
            }
        }
    }
    impl WidgetImpl for NiriWorkspacesWidget {}
    impl ButtonImpl for NiriWorkspacesWidget {}
}

glib::wrapper! {
    pub struct NiriWorkspacesWidget(ObjectSubclass<imp::NiriWorkspacesWidget>)
        @extends gtk::Button, gtk::Widget,
        @implements gio::ActionMap, gio::ActionGroup, gtk::ConstraintTarget, gtk::Accessible, gtk::Buildable, gtk::Native, gtk::Root, gtk::Actionable;
}

impl NiriWorkspacesWidget {
    pub fn new() -> Self {
        glib::Object::builder::<Self>().build()
    }
}
