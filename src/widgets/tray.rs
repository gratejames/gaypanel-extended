use crate::dbus::tray::Action;
use adw::prelude::*;
use adw::subclass::prelude::*;
use glib::Properties;
use gtk::glib::{self};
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

use gtk::{
    gio::{ActionEntry, SimpleActionGroup},
    glib::VariantTy,
};

mod imp {

    use gtk::{
        IconLookupFlags, Image,
        gdk::{MemoryTexture, Texture},
        glib::Bytes,
    };
    use system_tray::item::IconPixmap;

    use super::*;

    #[derive(Debug, Default, Properties, CompositeTemplate)]
    #[template(file = "resources/ui/widgets/system_tray.blp")]
    #[properties(wrapper_type = super::SystemTrayWidget)]
    pub struct SystemTrayWidget {
        #[property(get, set)]
        pub allow_bitmaps: RefCell<bool>,
        buttons: RefCell<Vec<gtk::Button>>,
        menus: RefCell<Vec<gtk::PopoverMenu>>,
        // For sending actions
        tx: RefCell<Option<async_channel::Sender<Action>>>,
    }

    impl SystemTrayWidget {
        /// Handles a dbus tray event.
        async fn handle(&self, event: dbus::tray::Event) {
            match event {
                Event::Add((item, menu)) => {
                    if let Some(button) = self.find_button(item.id.clone()) {
                        self.update_label(&button, item);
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
                        self.obj().append(&container);
                        self.buttons.borrow_mut().push(button.clone());
                        self.menus.borrow_mut().push(popover.clone());
                        self.update_label(&button, item);
                        if let Some(menu) = menu {
                            self.update_menu(&popover, menu).await;
                        }
                        button.connect_clicked(move |_| {
                            popover.popup();
                        });
                    }
                }
                Event::Remove(id) => {
                    let mut buttons = self.buttons.borrow_mut();
                    let mut menus = self.menus.borrow_mut();
                    let (Some(m), Some(b)) = (
                        menus.iter().position(|m| m.widget_name() == id),
                        buttons.iter().position(|b| b.widget_name() == id),
                    ) else {
                        return;
                    };
                    self.obj().remove(&buttons[b].parent().unwrap());
                    buttons.remove(b);
                    menus.remove(m);
                }
                Event::Update((item, menu)) => {
                    if let Some(popover) = self.find_menu(item.id.clone())
                        && let Some(menu) = menu
                    {
                        self.update_menu(&popover, menu).await;
                    }
                    if let Some(button) = self.find_button(item.id.clone()) {
                        self.update_label(&button, item);
                    }
                }
            }
        }

        /// Initialises gtk actions so menus can call `tray.activate` to activate dbus::tray menu items
        pub fn init_actions(&self) {
            let group = SimpleActionGroup::new();
            group.add_action_entries([ActionEntry::builder("activate")
                .parameter_type(Some(VariantTy::TUPLE))
                .activate(clone!(
                    #[strong(rename_to=this)]
                    self.obj(),
                    move |_, _, p| {
                        if let Ok(tx) = this.imp().tx.try_borrow()
                            && let Some(tx) = tx.clone()
                            && let Some(param) = p
                            && let Ok(Some(address)) = param.try_child_get::<String>(0)
                            && let Ok(Some(menu_path)) = param.try_child_get::<String>(1)
                            && let Ok(Some(submenu_id)) = param.try_child_get::<i32>(2)
                        {
                            glib::spawn_future(async move {
                                tx.send(Action::Activate(
                                    system_tray::client::ActivateRequest::MenuItem {
                                        address,
                                        menu_path,
                                        submenu_id,
                                    },
                                ))
                                .await
                                .unwrap();
                            });
                        }
                    }
                ))
                .build()]);
            self.obj().insert_action_group("tray", Some(&group));
        }

        /// Updates a label's information given tray info.
        pub fn update_label(&self, label: &gtk::Button, item: StatusNotifierItem) {
            let image = if let Some(pixmap) = item.icon_pixmap
                && self.obj().allow_bitmaps()
            {
                // https://specifications.freedesktop.org/status-notifier-item/latest/icon-pixmap.html
                // 32-bit ARGB
                let icon = pixmap.get(0).unwrap(); // get the first icon cause I don't fucking care
                let texture = MemoryTexture::new(
                    icon.width,
                    icon.height,
                    gtk::gdk::MemoryFormat::A8r8g8b8,
                    &Bytes::from_owned(icon.pixels.clone()),
                    icon.width as usize * 4,
                );
                let image = Image::from_paintable(Some(&texture));
                image.add_css_class("lowres-icon");
                image
            } else {
                let icon = gtk::IconTheme::default().lookup_icon(
                    &item.icon_name.unwrap_or_default(),
                    &["application-x-executable-symbolic"],
                    16,
                    1,
                    gtk::TextDirection::None,
                    IconLookupFlags::NONE,
                );
                Image::from_paintable(Some(&icon))
            };
            label.set_child(Some(&image));
        }

        /// Updates a menu for a label
        pub async fn update_menu(&self, popover: &gtk::PopoverMenu, tray_menu: TrayMenu) {
            let id = popover.widget_name().to_string();
            let (Some(address), Some(path)) = (
                dbus::tray::lookup_address(&id).await,
                dbus::tray::lookup_menu_path(&id).await,
            ) else {
                return;
            };
            popover.set_menu_model(Some(&gmenu_from_tray(tray_menu.submenus, &address, &path)));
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
            let mut rx = dbus::tray::rx();
            self.parent_constructed();
            self.init_actions();
            self.tx.replace(Some(dbus::tray::tx()));
            glib::spawn_future_local(clone!(
                #[strong(rename_to=this)]
                self.obj(),
                async move {
                    // First receive event backlog
                    for event in dbus::tray::cache().await {
                        this.imp().handle(event).await;
                    }
                    // Then listen for new events
                    loop {
                        this.imp()
                            .handle(match rx.recv().await {
                                Err(tokio::sync::broadcast::error::RecvError::Closed) => break,
                                Err(_) => continue,
                                Ok(e) => e,
                            })
                            .await
                    }
                }
            ));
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

fn gmenu_from_tray(items: Vec<MenuItem>, address: &str, path: &str) -> Menu {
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
                    g_item.set_action_and_target_value(
                        Some("tray.activate"),
                        Some(
                            &(
                                address.to_string().to_variant(),
                                path.to_string().to_variant(),
                                item.id.to_variant(),
                            )
                                .into(),
                        ),
                    );
                    section.append_item(&g_item);
                }
            }
        } else {
            menu.append_submenu(
                item.label.as_deref(),
                &gmenu_from_tray(item.submenu, address, path),
            );
        }
    }
    if section.n_items() > 0 {
        menu.append_section(None, &section);
    }
    menu
}
