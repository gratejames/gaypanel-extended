use adw::prelude::*;
use adw::subclass::prelude::*;
use glib::Properties;
use gtk::glib;
use gtk::{CompositeTemplate, gio};
use std::{cell::RefCell, time::Duration};

mod imp {

    use gtk::glib::clone;

    use super::*;

    #[derive(Debug, Default, Properties, CompositeTemplate)]
    #[template(file = "resources/ui/widgets/system_tray.blp")]
    #[properties(wrapper_type = super::SystemTrayWidget)]
    pub struct SystemTrayWidget {
        // #[property(get, set)]
        // pub show_all_outputs: RefCell<bool>,
    }

    impl SystemTrayWidget {
        fn init_listener(&self) {
            // let rx = wayland::workspaces::rx();
            // glib::spawn_future_local(clone!(
            //     #[strong(rename_to=obj)]
            //     self.obj(),
            //     async move {
            //         // Recv loop
            //         while let Ok(event) = rx.recv().await {
            //             match event {
            //                 wayland::workspaces::Event::Create => {
            //                     let label = gtk::Button::new();
            //                     label.set_valign(gtk::Align::Center);
            //                     obj.append(&label);
            //                 }
            //                 wayland::workspaces::Event::Remove => {
            //                     if let Some(child) = obj.first_child() {
            //                         obj.remove(&child);
            //                     }
            //                 }
            //                 // This is called after a create/remove event
            //                 wayland::workspaces::Event::Update(workspaces) => {
            //                     if let Some(mut child) =
            //                         obj.first_child().and_downcast::<gtk::Button>()
            //                     {
            //                         let show_labels = obj.show_labels();
            //                         for w in workspaces {
            //                             WorkspacesWidget::update_label(
            //                                 &child,
            //                                 &w.0,
            //                                 w.1,
            //                                 show_labels,
            //                                 &obj,
            //                             );
            //                             if let Some(sibling) =
            //                                 child.next_sibling().and_downcast::<gtk::Button>()
            //                             {
            //                                 child = sibling;
            //                             }
            //                         }
            //                     }
            //                 }
            //             }
            //         }
            //     }
            // ));
        }

        // Updates a label's information given tray info.
        pub fn update_label(label: &gtk::Button, info: &WorkspaceInfo) {}
    }

    #[glib::object_subclass]
    impl ObjectSubclass for SystemTrayWidget {
        const NAME: &'static str = "SystemTrayWidget";
        type Type = super::SystemTrayWidget;
        type ParentType = gtk::Box;

        fn class_init(klass: &mut Self::Class) {
            Self::bind_template(klass);
        }

        fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
            obj.init_template();
        }
    }

    #[glib::derived_properties]
    impl ObjectImpl for SystemTrayWidget {
        fn constructed(&self) {
            self.parent_constructed();
            self.init_listener();
        }
    }
    impl WidgetImpl for SystemTrayWidget {
        fn realize(&self) {
            self.parent_realize();
            // Populate self
            // for w in wayland::workspaces::INFOS_CACHE.read().unwrap().iter() {
            //     let label = gtk::Button::new();
            //     label.set_valign(gtk::Align::Center);
            //     WorkspacesWidget::update_label(&label, &w.0, w.1.clone(), show_labels, &obj);
            //     obj.append(&label);
            // }
            // glib::ControlFlow::Break
        }
    }
    impl BoxImpl for SystemTrayWidget {}
}

glib::wrapper! {
    pub struct SystemTrayWidget(ObjectSubclass<imp::SystemTrayWidget>)
        @extends gtk::Box, gtk::Widget,
        @implements gio::ActionMap, gio::ActionGroup, gtk::ConstraintTarget, gtk::Accessible, gtk::Buildable, gtk::Native, gtk::Root, gtk::Actionable;
}

impl SystemTrayWidget {
    pub fn new() -> Self {
        glib::Object::builder::<Self>().build()
    }
}
