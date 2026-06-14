use adw::prelude::*;
use adw::subclass::prelude::*;
use glib::Properties;
use gtk::glib;
use gtk::{CompositeTemplate, gio};

mod imp {

    use std::cell::RefCell;

    use gtk::glib::clone;
    use smithay_client_toolkit::workspace_manager::WorkspaceInfo;

    use crate::wayland;

    use super::*;

    #[derive(Debug, Default, Properties, CompositeTemplate)]
    #[template(file = "resources/ui/widgets/workspaces.blp")]
    #[properties(wrapper_type = super::WorkspacesWidget)]
    pub struct WorkspacesWidget {
        /// Show all workspaces from all outputs
        #[property(get, set)]
        pub show_all_outputs: RefCell<bool>,
        #[property(get, set)]
        pub show_labels: RefCell<bool>,
    }
    impl WorkspacesWidget {
        fn init_listener(&self) {
            let rx = wayland::workspaces::rx();
            glib::spawn_future_local(clone!(
                #[strong(rename_to=obj)]
                self.obj(),
                async move {
                    // Get monitor with GTK. FIXME unused for now, since I can't tell/haven't implemented how you get what monitor a workspace is associated with.
                    // let monitor = {
                    //     let display = adw::prelude::WidgetExt::display(&obj.clone());
                    //     display
                    //         .monitor_at_surface(&obj.native().unwrap().surface().unwrap())
                    //         .unwrap()
                    //         .connector()
                    //         .unwrap()
                    //         .to_string()
                    // };
                    // Recv loop
                    while let Ok(event) = rx.recv().await {
                        match event {
                            wayland::workspaces::Event::Create => {
                                let label = gtk::Button::new();
                                label.set_valign(gtk::Align::Center);
                                obj.append(&label);
                            }
                            wayland::workspaces::Event::Remove => {
                                if let Some(child) = obj.first_child() {
                                    obj.remove(&child);
                                }
                            }
                            // This is called after a create/remove event
                            wayland::workspaces::Event::Update(workspaces) => {
                                if let Some(mut child) =
                                    obj.first_child().and_downcast::<gtk::Button>()
                                {
                                    let show_labels = obj.show_labels();
                                    for w in workspaces {
                                        WorkspacesWidget::update_label(&child, &w, show_labels);
                                        if let Some(sibling) =
                                            child.next_sibling().and_downcast::<gtk::Button>()
                                        {
                                            child = sibling;
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            ));
        }

        // Updates a label's information given workspace info.
        pub fn update_label(label: &gtk::Button, info: &WorkspaceInfo, show_label: bool) {
            if wayland::workspaces::is_active(&info) {
                label.set_css_classes(&["selected"]);
            } else {
                label.remove_css_class("selected");
            }
            // Set label
            if show_label {
                label.set_label(&info.name);
            } else {
                label.set_label("");
            }
            // Set visible
            label.set_visible(!wayland::workspaces::is_hidden(&info));
            // FIXME Multi monitor stuff, legacy Niri-only code, commented
            // child.set_visible(
            //     w.output.is_none()
            //         || w.output.is_some_and(|o| o == monitor)
            //         || *self.show_all_outputs.borrow(),
            // );
        }
    }
    #[glib::object_subclass]
    impl ObjectSubclass for WorkspacesWidget {
        const NAME: &'static str = "WorkspacesWidget";
        type Type = super::WorkspacesWidget;
        type ParentType = gtk::Box;

        fn class_init(klass: &mut Self::Class) {
            Self::bind_template(klass);
        }

        fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
            obj.init_template();
        }
    }

    #[glib::derived_properties]
    impl ObjectImpl for WorkspacesWidget {
        fn constructed(&self) {
            self.init_listener();
            // Populate self
            let show_labels = self.obj().show_labels();
            for w in wayland::workspaces::INFOS_CACHE.read().unwrap().iter() {
                let label = gtk::Button::new();
                label.set_valign(gtk::Align::Center);
                WorkspacesWidget::update_label(&label, w, show_labels);
                self.obj().append(&label);
            }
        }
    }
    impl WidgetImpl for WorkspacesWidget {}
    impl BoxImpl for WorkspacesWidget {}
}

glib::wrapper! {
    pub struct WorkspacesWidget(ObjectSubclass<imp::WorkspacesWidget>)
        @extends gtk::Box, gtk::Widget,
        @implements gio::ActionMap, gio::ActionGroup, gtk::ConstraintTarget, gtk::Accessible, gtk::Buildable, gtk::Native, gtk::Root, gtk::Actionable;
}

impl WorkspacesWidget {
    pub fn new() -> Self {
        glib::Object::builder::<Self>().build()
    }
}
