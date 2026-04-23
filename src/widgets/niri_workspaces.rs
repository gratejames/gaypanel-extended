use adw::prelude::*;
use adw::subclass::prelude::*;
use glib::Properties;
use gtk::glib;
use gtk::{CompositeTemplate, gio};

mod imp {

    use std::cell::RefCell;

    use gtk::EventControllerScrollFlags;
    use niri_ipc::{Action, Event, Request, Response, Workspace};

    use super::*;

    #[derive(Debug, Default, Properties, CompositeTemplate)]
    #[template(file = "resources/ui/widgets/niri_workspaces.blp")]
    #[properties(wrapper_type = super::NiriWorkspacesWidget)]
    pub struct NiriWorkspacesWidget {
        /// Show all workspaces from all outputs
        #[property(get, set)]
        pub show_all_outputs: RefCell<bool>,
        #[property(get, set)]
        pub show_labels: RefCell<bool>,
    }

    impl NiriWorkspacesWidget {
        pub fn update_all(&self, mut workspaces: Vec<Workspace>, update_layout: bool) {
            let monitor = {
                let display = adw::prelude::WidgetExt::display(&self.obj().clone());
                display
                    .monitor_at_surface(&self.obj().native().unwrap().surface().unwrap())
                    .unwrap()
                    .connector()
                    .unwrap()
                    .to_string()
            };
            workspaces.sort_by(|a, b| a.idx.cmp(&b.idx));
            if update_layout {
                while let Some(child) = self.obj().first_child() {
                    child.remove_css_class("selected");
                    self.obj().remove(&child);
                }
                for w in workspaces {
                    let label = gtk::Button::new();
                    label.set_valign(gtk::Align::Center);
                    if w.is_active {
                        label.set_css_classes(&["selected"]);
                    }
                    label.connect_clicked(move |label| {
                        let mut socket = niri_ipc::socket::Socket::connect()
                            .expect("Not connected to a Niri session");
                        if label.has_css_class("selected") {
                            socket
                                .send(Request::Action(Action::ToggleOverview {}))
                                .expect("damn.....")
                                .unwrap();
                        } else {
                            socket
                                .send(Request::Action(Action::FocusWorkspace {
                                    reference: niri_ipc::WorkspaceReferenceArg::Id(w.id),
                                }))
                                .expect("damn.....")
                                .unwrap();
                        }
                    });
                    if *self.show_labels.borrow() {
                        label.set_label(&w.name.unwrap_or(format!("{}", w.idx)));
                    } else {
                        label.set_label("");
                    }
                    label.set_visible(
                        w.output.is_none()
                            || w.output.is_some_and(|o| o == monitor)
                            || *self.show_all_outputs.borrow(),
                    );
                    self.obj().append(&label);
                }
            } else {
                let mut child = self.obj().first_child().unwrap();
                for w in workspaces {
                    if w.is_active {
                        child.set_css_classes(&["selected"]);
                    } else {
                        child.remove_css_class("selected");
                    }
                    child.set_visible(
                        w.output.is_none()
                            || w.output.is_some_and(|o| o == monitor)
                            || *self.show_all_outputs.borrow(),
                    );
                    if let Some(sibling) = child.next_sibling() {
                        child = sibling;
                    }
                }
            }
        }

        // TODO: Maybe dynamically update individual indicators when things change? No idea how to do that without it being... on a timer... lol
        fn init_update_timer(&self) {
            let (tx, rx) = async_channel::bounded(1);
            let mut socket =
                niri_ipc::socket::Socket::connect().expect("Not connected to a Niri session");
            let reply = socket.send(Request::EventStream).expect("damn.....");
            let this = glib::clone::Downgrade::downgrade(&self);
            if matches!(reply, Ok(Response::Handled)) {
                std::thread::spawn(move || {
                    let mut read_event = socket.read_events();
                    let mut workspaces: Vec<Workspace> = vec![];
                    while let Ok(e) = read_event() {
                        let mut workspaces_changed = false;
                        let update = match e {
                            Event::WorkspacesChanged {
                                workspaces: workspaces_new,
                            } => {
                                workspaces = workspaces_new;
                                workspaces_changed = true;
                                true
                            }
                            Event::WorkspaceActivated { id, focused: _ } => {
                                workspaces.iter_mut().for_each(|w| {
                                    w.is_active = w.id == id;
                                });
                                true
                            }
                            _ => false,
                        };
                        if update {
                            let tx = tx.clone();
                            let workspaces = workspaces.clone();
                            gio::spawn_blocking(move || {
                                tx.send_blocking((workspaces, workspaces_changed)).unwrap();
                            });
                        }
                    }
                });
            }
            glib::spawn_future_local(async move {
                while let Ok(workspaces) = rx.recv().await {
                    if let Some(a) = this.upgrade() {
                        a.update_all(workspaces.0, workspaces.1)
                    };
                }
            });
        }
    }

    #[glib::object_subclass]
    impl ObjectSubclass for NiriWorkspacesWidget {
        const NAME: &'static str = "NiriWorkspacesWidget";
        type Type = super::NiriWorkspacesWidget;
        type ParentType = gtk::Box;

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
            self.init_update_timer();
            let controller = gtk::EventControllerScroll::new(EventControllerScrollFlags::VERTICAL);
            controller.connect_scroll(|_, _, b| {
                let mut socket =
                    niri_ipc::socket::Socket::connect().expect("Not connected to a Niri session");
                if b > 0. {
                    socket
                        .send(Request::Action(Action::FocusWorkspaceDown {}))
                        .unwrap()
                        .unwrap();
                } else {
                    socket
                        .send(Request::Action(Action::FocusWorkspaceUp {}))
                        .unwrap()
                        .unwrap();
                }
                glib::Propagation::Proceed
            });
            self.obj().add_controller(controller);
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
    impl BoxImpl for NiriWorkspacesWidget {}
}

glib::wrapper! {
    pub struct NiriWorkspacesWidget(ObjectSubclass<imp::NiriWorkspacesWidget>)
        @extends gtk::Box, gtk::Widget,
        @implements gio::ActionMap, gio::ActionGroup, gtk::ConstraintTarget, gtk::Accessible, gtk::Buildable, gtk::Native, gtk::Root, gtk::Actionable;
}

impl NiriWorkspacesWidget {
    pub fn new() -> Self {
        glib::Object::builder::<Self>().build()
    }
}
