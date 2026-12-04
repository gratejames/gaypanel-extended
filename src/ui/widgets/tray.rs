use adw::prelude::*;
use adw::subclass::prelude::*;
use glib::Properties;
use gtk::glib::{self};
use gtk::{CompositeTemplate, gio};
use gtk::{
    gio::{Menu, ThemedIcon},
    glib::clone,
};
use std::cell::RefCell;
use system_tray::menu::MenuItem;
use system_tray::{item::StatusNotifierItem, menu::TrayMenu};

use gtk::{
    gio::{ActionEntry, SimpleActionGroup},
    glib::VariantTy,
};

mod imp {

    use gtk::{Align, IconLookupFlags, Image, gdk::MemoryTexture, glib::Bytes};

    use crate::{
        core::{Module, dbus::Tray},
        setup_css_box,
    };

    use super::*;

    type Event = <Tray as Module>::Event;
    type Action = <Tray as Module>::Action;

    #[derive(Debug, Default, Properties, CompositeTemplate)]
    #[template(file = "resources/ui/widgets/system_tray.blp")]
    #[properties(wrapper_type = super::SystemTrayWidget)]
    pub struct SystemTrayWidget {
        #[property(get, set)]
        pub allow_bitmaps: RefCell<bool>,
        buttons: RefCell<Vec<gtk::MenuButton>>,
    }

    impl SystemTrayWidget {
        /// Handles a dbus tray event.
        async fn handle(&self, event: Event) {
            match event {
                Event::Add((item, menu)) => {
                    if let Some(button) = self.find_button(item.id.clone()) {
                        self.update_label(&button, item);
                    } else {
                        let button = gtk::MenuButton::builder()
                            .valign(Align::Center)
                            .name(&item.id)
                            .css_classes(["widget"])
                            .valign(Align::Fill)
                            .build();
                        self.obj().append(&button);
                        self.buttons.borrow_mut().push(button.clone());
                        self.update_label(&button, item);
                        setup_css_box!(self);
                        if let Some(menu) = menu {
                            self.update_menu(&button, menu).await;
                        }
                    }
                }
                Event::Remove(id) => {
                    let mut buttons = self.buttons.borrow_mut();
                    if let Some(b) = buttons.iter().position(|b| b.widget_name() == id) {
                        self.obj().remove(&buttons[b]);
                        buttons.remove(b);
                    }
                }
                Event::Update((item, menu)) => {
                    if let Some(button) = self.find_button(item.id.clone()) {
                        self.update_label(&button, item);
                        if let Some(menu) = menu {
                            self.update_menu(&button, menu).await;
                        }
                    }
                }
            }
        }

        /// Initialises gtk actions so menus can call `tray.activate` to activate dbus::tray menu items
        pub fn init_actions(&self) {
            let group = SimpleActionGroup::new();
            group.add_action_entries([ActionEntry::builder("activate")
                .parameter_type(Some(VariantTy::TUPLE))
                .activate(move |_, _, p| {
                    if let Some(param) = p
                        && let Ok(Some(address)) = param.try_child_get::<String>(0)
                        && let Ok(Some(menu_path)) = param.try_child_get::<String>(1)
                        && let Ok(Some(submenu_id)) = param.try_child_get::<i32>(2)
                    {
                        glib::spawn_future(async move {
                            Tray::act(Action::Activate(
                                system_tray::client::ActivateRequest::MenuItem {
                                    address,
                                    menu_path,
                                    submenu_id,
                                },
                            ))
                            .await;
                        });
                    }
                })
                .build()]);
            self.obj().insert_action_group("tray", Some(&group));
        }

        /// Updates a label's information given tray info.
        pub fn update_label(&self, label: &gtk::MenuButton, item: StatusNotifierItem) {
            let image = if self.obj().allow_bitmaps()
                && let Some(pixmap) = item.icon_pixmap.and_then(|mut p| {
                    p.sort_by(|a, b| (b.width * b.height).cmp(&(a.width * a.height)));
                    Some(p)
                }) // sorts by size, largest first
                && let Some(icon) = pixmap.first()
            {
                // https://specifications.freedesktop.org/status-notifier-item/latest/icon-pixmap.html
                // 32-bit ARGB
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
                    &[
                        &format!("{}-symbolic", item.id),
                        // fallback if:
                        // - there are no bitmap icons provided, or using them is disabled by the user
                        // - the icon cannot be found
                        // - searching for a symbolic variant of the icon turns up nothing
                        "application-x-executable-symbolic",
                    ],
                    16,
                    1,
                    gtk::TextDirection::None,
                    IconLookupFlags::PRELOAD,
                );
                Image::from_paintable(Some(&icon))
            };
            label.set_child(Some(&image));
        }

        /// Updates a menu for a label
        pub async fn update_menu(&self, popover: &gtk::MenuButton, tray_menu: TrayMenu) {
            let id = popover.widget_name().to_string();
            let (Some(address), Some(path)) = (
                Tray::lookup_address(&id).await,
                Tray::lookup_menu_path(&id).await,
            ) else {
                return;
            };
            popover.set_menu_model(Some(&gmenu_from_tray(tray_menu.submenus, &address, &path)));
        }

        /// Finds a tray button given an ID.
        pub fn find_button(&self, id: String) -> Option<gtk::MenuButton> {
            self.buttons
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
            let mut rx = Tray::rx();
            self.parent_constructed();
            self.init_actions();
            glib::spawn_future_local(clone!(
                #[strong(rename_to=this)]
                self.obj(),
                async move {
                    // First receive event backlog
                    for event in Tray::recall().await {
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

        fn dispatch_properties_changed(&self, p: &[glib::ParamSpec]) {
            for s in p {
                if s.name() == "css-classes" {
                    setup_css_box!(self);
                }
            }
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
