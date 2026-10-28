use adw::prelude::*;
use adw::subclass::prelude::*;
use glib::Properties;
use gtk::glib;
use gtk::{CompositeTemplate, gio};
use std::cell::RefCell;
use system_tray::{item::StatusNotifierItem, menu::TrayMenu};

mod imp {

    use gtk::glib::clone;

    use crate::dbus::{self, tray::Event};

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
            let mut rx = dbus::tray::rx();
            glib::spawn_future_local(clone!(
                #[strong(rename_to=this)]
                self.obj(),
                async move {
                    while let Some(event) = rx.recv().await {
                        match event {
                            Event::Add((item, menu)) => {
                                if let Some(button) = this.imp().find_label(item.id.clone()) {
                                    this.imp().update_label(&button, item);
                                } else {
                                    let button = gtk::Button::builder()
                                        .valign(gtk::Align::Center)
                                        .name(&item.id)
                                        // TODO hardcoded pill style
                                        .css_classes(["thin-pill", "widget", "flat"])
                                        .build();
                                    this.append(&button);
                                    this.imp().update_label(&button, item);
                                    if let Some(menu) = menu {
                                        this.imp().update_menu_for_label(&button, menu);
                                    }
                                }
                            }
                            Event::Remove(id) => {
                                if let Some(button) = this.imp().find_label(id) {
                                    this.remove(&button);
                                }
                            }
                            Event::Update((item, menu)) => {
                                if let Some(button) = this.imp().find_label(item.id.clone()) {
                                    this.imp().update_label(&button, item);
                                    if let Some(menu) = menu {
                                        this.imp().update_menu_for_label(&button, menu);
                                    }
                                }
                            }
                        }
                    }
                }
            ));
        }

        /// Updates a label's information given tray info.
        pub fn update_label(&self, label: &gtk::Button, item: StatusNotifierItem) {
            label.set_icon_name(&if let Some(name) = item.icon_name {
                name
            } else {
                "application-x-executable-symbolic".to_string()
            })
        }

        /// Updates a menu for a label
        pub fn update_menu_for_label(&self, label: &gtk::Button, menu: TrayMenu) {
            println!("update menu");
        }

        /// Finds a tray button given an ID.
        pub fn find_label(&self, id: String) -> Option<gtk::Button> {
            let mut child = self.obj().first_child();
            while let Some(child_inner) = child {
                if child_inner.widget_name() == id {
                    return child_inner
                        .downcast::<gtk::Button>()
                        .map_or(None, |b| Some(b));
                }
                child = child_inner.next_sibling();
            }
            None
        }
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
    impl WidgetImpl for SystemTrayWidget {}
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
