use adw::prelude::*;
use adw::subclass::prelude::*;
use glib::Properties;
use gtk::glib;
use gtk::{CompositeTemplate, gio};

mod imp {

    use std::{cell::RefCell, time::Duration};

    use gtk::glib::clone;
    use smithay_client_toolkit::workspace_manager::WorkspaceInfo;

    use crate::core::wayland;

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
                                        WorkspacesWidget::update_label(
                                            &child,
                                            &w.0,
                                            w.1,
                                            show_labels,
                                            &obj,
                                        );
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
        pub fn update_label(
            label: &gtk::Button,
            info: &WorkspaceInfo,
            monitor_name: Option<String>,
            show_label: bool,
            obj: &super::WorkspacesWidget,
        ) {
            if wayland::workspaces::is_active(info) {
                label.set_css_classes(&["selected"]);
            } else {
                label.remove_css_class("selected");
            }
            if wayland::workspaces::is_urgent(info) {
                label.add_css_class("urgent");
            } else {
                label.remove_css_class("urgent");
            }
            // Set label
            if show_label {
                label.set_label(&info.name);
            } else {
                label.set_label("");
            }
            // Set visible
            label.set_visible(!wayland::workspaces::is_hidden(info));
            // Get monitor with GTK.
            // Set visibility to false if the monitor names don't match.
            if let Some(workspace_monitor_name) = monitor_name.clone()
                && let Some(native) = obj.native()
                && let Some(surface) = native.surface()
                && !*obj.imp().show_all_outputs.borrow()
            {
                let bar_monitor_name = {
                    let display = adw::prelude::WidgetExt::display(&obj.clone());
                    display
                        .monitor_at_surface(&surface)
                        .unwrap()
                        .connector()
                        .unwrap()
                        .to_string()
                };

                if workspace_monitor_name != bar_monitor_name {
                    label.set_visible(false)
                }
            }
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
            self.parent_constructed();
            self.init_listener();
        }
    }
    impl WidgetImpl for WorkspacesWidget {
        fn realize(&self) {
            self.parent_realize();
            // Populate self
            let obj = self.obj().clone();
            glib::timeout_add_local(Duration::from_millis(100), move || {
                // Cursed! There's no event to listen for when a widget has been realised *in the monitor it's been intended for*, so I have to do this.
                // Worst comes to worst, this will always update after an event has been sent...
                let show_labels = obj.show_labels();
                for w in wayland::workspaces::INFOS_CACHE.read().unwrap().iter() {
                    let label = gtk::Button::new();
                    label.set_valign(gtk::Align::Center);
                    WorkspacesWidget::update_label(&label, &w.0, w.1.clone(), show_labels, &obj);
                    obj.append(&label);
                }
                glib::ControlFlow::Break
            });
        }
    }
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
