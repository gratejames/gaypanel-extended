use super::*;
use glib::Properties;
use gtk::glib;
use gtk::{CompositeTemplate, gio};

mod imp {
    use std::cell::RefCell;

    use adw::ActionRow;
    use gtk::{
        Align, Button, ClosureExpression, Expression, FilterListModel, IconSize, Image, ListBox,
        ListItem, NoSelection, SearchEntry, SignalListItemFactory, StringFilter,
        gio::{AppInfo, AppLaunchContext, ListStore},
        glib::{SignalHandlerId, closure},
    };

    use crate::{setup_css, ui::dialog::Position};

    use super::*;

    #[derive(Debug, Properties, CompositeTemplate)]
    #[template(file = "resources/ui/widgets/launcher.blp")]
    #[properties(wrapper_type = super::LauncherWidget)]
    pub struct LauncherWidget {
        #[property(get, set, builder(Align::Start))]
        pub p_valign: RefCell<Align>,
        #[property(get, set, builder(Align::Center))]
        pub p_halign: RefCell<Align>,
        #[property(get, set)]
        pub popover: RefCell<dialog::ShellDialog>,
        #[property(set=Self::set_icon_name)]
        pub icon_name: RefCell<String>,
        #[property(set=Self::set_label)]
        pub label: RefCell<String>,
        #[template_child]
        pub list_view: TemplateChild<gtk::ListView>,
        #[template_child]
        pub search: TemplateChild<SearchEntry>,
        #[template_child]
        pub button: TemplateChild<Button>,
    }

    impl Default for LauncherWidget {
        fn default() -> Self {
            Self {
                p_valign: RefCell::new(Align::Start),
                p_halign: RefCell::new(Align::Center),
                popover: Default::default(),
                icon_name: Default::default(),
                label: Default::default(),
                list_view: Default::default(),
                search: Default::default(),
                button: Default::default(),
            }
        }
    }

    #[glib::object_subclass]
    impl ObjectSubclass for LauncherWidget {
        const NAME: &'static str = "LauncherWidget";
        type Type = super::LauncherWidget;
        type ParentType = gtk::Box;

        fn class_init(klass: &mut Self::Class) {
            Self::bind_template(klass);
        }

        fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
            obj.init_template();
        }
    }

    #[glib::derived_properties]
    impl ObjectImpl for LauncherWidget {
        fn constructed(&self) {
            // Initialize list store/backend
            let list_store = ListStore::new::<AppInfo>();
            let factory = SignalListItemFactory::new();
            let expression = ClosureExpression::new::<String>(
                [] as [Expression; 0],
                closure!(|object: glib::Object| {
                    if let Some(info) = object.downcast_ref::<AppInfo>() {
                        let name = info.name().to_string().clone();
                        Some(name)
                    } else {
                        Some(String::new())
                    }
                }),
            );
            let filter = StringFilter::new(Some(expression));
            let filter_model = FilterListModel::new(Some(list_store.clone()), Some(filter.clone()));
            let popover = self.popover.clone();
            factory.connect_setup(move |_, list_item| {
                let button = Button::builder()
                    .icon_name("go-next-symbolic")
                    .valign(Align::Center)
                    .css_classes(["flat"])
                    .build();
                let image = Image::from_icon_name("application-x-executable");
                let row = ActionRow::builder()
                    .use_markup(false)
                    .activatable_widget(&button)
                    .build();
                let list_box = ListBox::builder().css_classes(["boxed-list"]).build();
                let list_item = list_item
                    .downcast_ref::<ListItem>()
                    .expect("Needs to be ListItem");
                image.set_icon_size(IconSize::Large);
                list_box.append(&row);
                row.add_suffix(&button);
                row.add_prefix(&image);
                unsafe {
                    row.set_data("image", image);
                }
                list_item.set_child(Some(&list_box));
                list_item.set_activatable(false);
            });
            factory.connect_bind(move |_, list_item| {
                let list_item = list_item
                    .downcast_ref::<ListItem>()
                    .expect("Needs to be ListItem");
                let info = list_item
                    .item()
                    .and_downcast::<AppInfo>()
                    .unwrap();
                let row = list_item
                    .child()
                    .and_downcast::<ListBox>()
                    .unwrap()
                    .row_at_index(0)
                    .and_downcast::<ActionRow>()
                    .unwrap();

                let popover = popover.clone();
                let button = row.activatable_widget().and_downcast::<Button>().unwrap();

                // Set title/subtitle
                row.set_title(&info.name());
                if let Some(description) = info.description() {
                    row.set_subtitle(&description);
                }

                // Set icons
                let image = unsafe {
                    row.data::<Image>("image").unwrap().as_ref()
                };
                if let Some(icon) = info.icon() {
                    image.set_from_gicon(&icon);
                } else {
                    image.set_icon_name(Some("application-x-executable"));
                }

                // Connect activated
                let clicked = button.connect_clicked(move |_| {
                    info.launch(&[], AppLaunchContext::NONE)
                        .expect("Application could not launch. Perhaps this should be shown as a notification of sorts...");
                    popover.borrow().close();
                });
                unsafe {
                    if let Some(clicked) = button.data::<SignalHandlerId>("onclick") {
                        button.disconnect(clicked.read());
                    }
                    button.set_data("onclick", clicked);
                }

                // Recalculate row size
                row.size_request();
            });

            self.search.connect_changed(move |s| {
                if !s.text().is_empty() {
                    filter.set_search(Some(&s.text()));
                } else {
                    filter.set_search(None);
                }
            });

            self.list_view
                .set_model(Some(&NoSelection::new(Some(filter_model))));
            self.list_view.set_factory(Some(&factory));
            self.list_view.remove_css_class("view");
            // Set up popover
            let popover = self.popover.clone();
            let search = self.search.clone();
            let this = self.obj().clone();
            self.button.connect_clicked(move |_| {
                let mut info: Vec<AppInfo> = AppInfo::all()
                    .into_iter()
                    .filter(|a| a.should_show())
                    .collect();
                popover
                    .borrow()
                    .popup(Position::Align(this.p_halign(), this.p_valign()));
                search.set_text("");
                search.grab_focus();

                // Reload info
                info.sort_by_key(|a| a.name());
                list_store.remove_all();
                list_store.extend_from_slice(&info);
            });
        }

        fn dispatch_properties_changed(&self, p: &[glib::ParamSpec]) {
            for s in p {
                if s.name() == "css-classes" {
                    setup_css!(self);
                }
            }
        }
    }
    impl WidgetImpl for LauncherWidget {}
    impl BoxImpl for LauncherWidget {}

    impl LauncherWidget {
        fn set_icon_name(&self, val: String) {
            self.button.set_icon_name(&val);
        }

        fn set_label(&self, val: String) {
            self.button.set_label(&val);
        }
    }
}

glib::wrapper! {
    pub struct LauncherWidget(ObjectSubclass<imp::LauncherWidget>)
        @extends gtk::Box, gtk::Widget,
        @implements gio::ActionMap, gio::ActionGroup, gtk::ConstraintTarget, gtk::Accessible, gtk::Buildable, gtk::Native, gtk::Root, gtk::Actionable;
}

impl LauncherWidget {
    pub fn new() -> Self {
        glib::Object::builder::<Self>().build()
    }
}
