use adw::subclass::prelude::*;
use glib::Properties;
use gtk::glib;
use gtk::{CompositeTemplate, gio};

mod imp {

    use std::{cell::RefCell, sync::mpsc};

    use gtk::glib::subclass::ObjectImplWeakRef;
    use niri_ipc::{Event, Request, Response, Workspace};

    use super::*;

    // thank you random stackoverflow user <3
    thread_local!(
        static GLOBAL: RefCell<
            Option<(
                ObjectImplWeakRef<NiriWorkspacesWidget>,
                mpsc::Receiver<Vec<Workspace>>,
            )>,
        > = RefCell::new(None);
    );

    #[derive(Debug, Default, Properties, CompositeTemplate)]
    #[template(file = "resources/ui/widgets/niri_workspaces.blp")]
    #[properties(wrapper_type = super::NiriWorkspacesWidget)]
    pub struct NiriWorkspacesWidget {
        #[template_child]
        pub test: TemplateChild<gtk::Label>,
    }

    impl NiriWorkspacesWidget {
        pub fn update_all(&self, mut workspaces: Vec<Workspace>) {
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

        // TODO: Maybe dynamically update individual indicators when things change? No idea how to do that without it being... on a timer... lol
        fn init_update_timer(&self) {
            let (tx, rx) = mpsc::channel();
            let mut socket =
                niri_ipc::socket::Socket::connect().expect("Not connected to a Niri session");
            let reply = socket.send(Request::EventStream).expect("damn.....");
            let this = glib::clone::Downgrade::downgrade(&self);
            GLOBAL.with(|global| {
                *global.borrow_mut() = Some((this, rx));
            });
            // Listen for niri events
            std::thread::spawn(move || {
                if matches!(reply, Ok(Response::Handled)) {
                    let mut read_event = socket.read_events();
                    let mut workspaces: Vec<Workspace> = vec![];
                    while let Ok(e) = read_event() {
                        let update = match e {
                            Event::WorkspacesChanged {
                                workspaces: workspaces_new,
                            } => {
                                workspaces = workspaces_new;
                                true
                            }
                            Event::WorkspaceActivated { id, focused: _ } => {
                                workspaces.iter_mut().for_each(|w| {
                                    w.is_active = if w.id == id { true } else { false };
                                });
                                true
                            }
                            _ => false,
                        };
                        if update {
                            tx.send(workspaces.clone()).unwrap();
                            glib::MainContext::default().invoke(|| {
                                update_niri_widget();
                            });
                        }
                    }
                }
            });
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
            //self.update_all();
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

    fn update_niri_widget() {
        GLOBAL.with(|global| {
            if let Some((widget, rx)) = &*global.borrow() {
                let received: Vec<Workspace> = rx.recv().unwrap();
                widget.upgrade().unwrap().update_all(received);
            }
        });
    }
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
