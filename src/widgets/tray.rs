use adw::prelude::*;
use adw::subclass::prelude::*;
use glib::Properties;
use gtk::glib;
use gtk::{CompositeTemplate, gio};
use gtk::{
    Orientation,
    gio::{Menu, MenuModel, ThemedIcon},
    glib::clone,
};
use std::cell::RefCell;
use system_tray::menu::MenuItem;
use system_tray::{item::StatusNotifierItem, menu::TrayMenu};

use crate::dbus::{self, tray::Event};

mod imp {
    use super::*;

    #[derive(Debug, Default, Properties, CompositeTemplate)]
    #[template(file = "resources/ui/widgets/system_tray.blp")]
    #[properties(wrapper_type = super::SystemTrayWidget)]
    pub struct SystemTrayWidget {
        // #[property(get, set)]
        // pub show_all_outputs: RefCell<bool>,
        buttons: RefCell<Vec<gtk::Button>>,
        menus: RefCell<Vec<gtk::PopoverMenu>>,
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
                                if let Some(button) = this.imp().find_button(item.id.clone()) {
                                    this.imp().update_label(&button, item);
                                } else {
                                    let button = gtk::Button::builder()
                                        .valign(gtk::Align::Center)
                                        .name(&item.id)
                                        // TODO hardcoded pill style
                                        .css_classes(["thin-pill", "widget", "flat"])
                                        .build();
                                    let popover = gtk::PopoverMenu::from_model(MenuModel::NONE);
                                    let container = gtk::Box::new(Orientation::Vertical, 0);
                                    popover.set_widget_name(&item.id);
                                    container.append(&popover);
                                    container.append(&button);
                                    this.append(&container);
                                    this.imp().buttons.borrow_mut().push(button.clone());
                                    this.imp().menus.borrow_mut().push(popover.clone());
                                    this.imp().update_label(&button, item);
                                    if let Some(menu) = menu {
                                        this.imp().update_menu(&popover, menu);
                                    }
                                    button.connect_clicked(move |_| {
                                        popover.popup();
                                    });
                                }
                            }
                            Event::Remove(id) => {
                                let mut buttons = this.imp().buttons.borrow_mut();
                                let mut menus = this.imp().menus.borrow_mut();
                                let (Some(m), Some(b)) = (
                                    menus.iter().position(|m| m.widget_name() == id),
                                    buttons.iter().position(|b| b.widget_name() == id),
                                ) else {
                                    return;
                                };
                                this.remove(&buttons[b].parent().unwrap());
                                buttons.remove(b);
                                menus.remove(m);
                            }
                            Event::Update((item, menu)) => {
                                if let Some(popover) = this.imp().find_menu(item.id.clone())
                                    && let Some(menu) = menu
                                {
                                    this.imp().update_menu(&popover, menu);
                                }
                                if let Some(button) = this.imp().find_button(item.id.clone()) {
                                    this.imp().update_label(&button, item);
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
        pub fn update_menu(&self, popover: &gtk::PopoverMenu, tray_menu: TrayMenu) {
            popover.set_menu_model(Some(&gmenu_from_tray(tray_menu.submenus)));
        }

        /// Finds a tray button given an ID.
        pub fn find_button(&self, id: String) -> Option<gtk::Button> {
            self.buttons
                .borrow()
                .iter()
                .find(|b| b.widget_name() == id)
                .cloned()
        }

        /// Finds a tray menu given an ID.
        pub fn find_menu(&self, id: String) -> Option<gtk::PopoverMenu> {
            self.menus
                .borrow()
                .iter()
                .find(|b| b.widget_name() == id)
                .cloned()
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

fn gmenu_from_tray(items: Vec<MenuItem>) -> Menu {
    let menu = Menu::new();
    let mut section = Menu::new();
    for item in items {
        if item.submenu.is_empty() {
            match item.menu_type {
                system_tray::menu::MenuType::Separator => {
                    menu.append_section(None, &section);
                    section = Menu::new();
                }
                _ => {
                    // TODO: item.toggle_type and item.toggle_state
                    let g_item = gio::MenuItem::new(item.label.as_deref(), None);
                    if let Some(icon_name) = item.icon_name {
                        g_item.set_icon(&ThemedIcon::from_names(&[&icon_name]));
                    }
                    section.append_item(&g_item);
                }
            }
        } else {
            menu.append_submenu(item.label.as_deref(), &gmenu_from_tray(item.submenu));
        }
    }
    if section.n_items() > 0 {
        menu.append_section(None, &section);
    }
    menu
}
