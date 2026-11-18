use super::*;
use crate::ui::dialog::base::Position;
use std::{
    cell::{OnceCell, RefCell},
    time::Duration,
};

use adw::ActionRow;
use gtk::{
    Align, Button, ClosureExpression, CompositeTemplate, Expression, FilterListModel, IconSize,
    Image, ListBox, ListItem, NoSelection, SearchEntry, SignalListItemFactory, StringFilter,
    gio::{AppInfo, AppLaunchContext, ListStore},
    glib::{self, ControlFlow, Properties, SignalHandlerId, closure},
};

mod imp {
    use gtk::{SortListModel, StringSorter, gio::AppInfoMonitor};

    use crate::ui::{components::action_button::ActionButton, dialog::base::ShellDialog};

    use super::*;

    #[derive(Debug, Default, Properties, CompositeTemplate)]
    #[template(file = "resources/ui/widgets/launcher.blp")]
    #[properties(wrapper_type = super::Launcher)]
    pub struct Launcher {
        #[property(get, set)]
        pub(super) dialog: RefCell<ShellDialog>,
        #[template_child]
        pub(super) list_view: TemplateChild<gtk::ListView>,
        #[template_child]
        pub(super) stack: TemplateChild<gtk::Stack>,
        #[template_child]
        pub(super) search: TemplateChild<SearchEntry>,
        pub(super) list_store: OnceCell<ListStore>,
        pub(super) launch_context: OnceCell<AppLaunchContext>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for Launcher {
        const NAME: &'static str = "LauncherWidget";
        type Type = super::Launcher;
        type ParentType = gtk::Widget;

        fn class_init(klass: &mut Self::Class) {
            Self::bind_template(klass);
        }

        fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
            obj.init_template();
        }
    }

    #[glib::derived_properties]
    impl ObjectImpl for Launcher {
        fn constructed(&self) {
            let ctx = AppLaunchContext::new();
            let this = self.obj().clone();
            let stack = self.stack.clone();
            ctx.connect_launched(move |_, _, _| {
                stack.set_visible_child_name("loading");
            });
            ctx.connect_launched(move |_, _, _| {
                this.close();
            });
            self.launch_context.set(ctx).unwrap();
            self.list_store.set(self.init_list()).unwrap();
            // (Re)loading info
            let this = self.obj().clone();
            AppInfoMonitor::get().connect_changed(move |_| {
                this.reload();
            });
            self.obj().reload();
        }
    }

    impl WidgetImpl for Launcher {}

    impl Launcher {
        /// Initialize the ListView with a factory and the following model:
        ///  - SortListModel -> FilterListModel -> ListStore
        fn init_list(&self) -> ListStore {
            // ListStore for app info
            let list_store = ListStore::new::<AppInfo>();

            // Factory for ListView UI
            let factory = {
                let this = self.obj().clone();
                let factory = SignalListItemFactory::new();
                factory.connect_setup(move |_, list_item| {
                    let button = ActionButton::new();
                    let list_item = list_item
                        .downcast_ref::<ListItem>()
                        .expect("Needs to be ListItem");
                    button.add_css_class("card");
                    button.add_css_class("padded");
                    button.set_toggleable(false);
                    button.add_suffix(&Image::from_icon_name("window-new-symbolic"));
                    button.imp().image.set_visible(true);
                    button.imp().image.set_icon_size(IconSize::Large);
                    list_item.set_child(Some(&button));
                    list_item.set_activatable(false);
                });
                factory.connect_bind(move |_, list_item| {
                    let list_item = list_item
                        .downcast_ref::<ListItem>()
                        .expect("Needs to be ListItem");
                    let info = list_item.item().and_downcast::<AppInfo>().unwrap();
                    let button = list_item.child().and_downcast::<ActionButton>().unwrap();

                    // Set title/subtitle
                    button.set_title(info.name());
                    if let Some(description) = info.description() {
                        button.set_subtitle(Some(description));
                    } else {
                        button.set_subtitle(None::<&str>);
                    }

                    // Set icons
                    if let Some(icon) = info.icon() {
                        button.imp().image.set_from_gicon(&icon);
                    } else {
                        button
                            .imp()
                            .image
                            .set_icon_name(Some("application-x-executable"));
                    }

                    // Connect activated
                    let this = this.clone();
                    let clicked = button.connect_clicked(move |_| {
                        let _ = info.launch(&[], this.imp().launch_context.get());
                    });
                    unsafe {
                        if let Some(clicked) = button.data::<SignalHandlerId>("onclick") {
                            button.disconnect(clicked.read());
                        }
                        button.set_data("onclick", clicked);
                    }

                    // Recalculate row size
                    button.size_request();
                });
                factory
            };

            // Closure expression to turn AppInfo entries into strings for sorting/filtering
            let expression = ClosureExpression::new::<String>(
                [] as [Expression; 0],
                closure!(|object: glib::Object| {
                    if let Some(info) = object.downcast_ref::<AppInfo>() {
                        let name = info.name().to_string().clone();
                        let desc = info.description().unwrap_or_default().to_string().clone();
                        Some(format!("{name}{desc}"))
                    } else {
                        Some(String::new())
                    }
                }),
            );

            // SortListModel to sort results alphabetically
            let sort_model = SortListModel::new(
                Some(list_store.clone()),
                Some(StringSorter::new(Some(expression.clone()))),
            );

            // FilterListModel for searching
            let filter_model = {
                let filter = StringFilter::new(Some(expression.clone()));
                let model = FilterListModel::new(Some(sort_model.clone()), Some(filter.clone()));

                self.search.connect_changed(move |s| {
                    if !s.text().is_empty() {
                        filter.set_search(Some(&s.text()));
                    } else {
                        filter.set_search(None);
                    }
                });
                model
            };

            // ..and, finally, the selection model, which is a NoSelection, because we actually don't
            // want users to select anything. (rows should be activatable but not selectable)
            let selection_model = NoSelection::new(Some(filter_model));

            // One of the things I love the most about application launchers is hitting "enter" after my
            // search to just *launch whatever shows up*. So. I am doing that.
            self.search.connect_activate(clone!(
                #[strong(rename_to=launch_context)]
                self.launch_context,
                #[strong(rename_to=list_view)]
                self.list_view,
                move |_| {
                    if let Some(info) = list_view.model().unwrap().item(0).and_downcast::<AppInfo>()
                    {
                        let _ = info.launch(&[], launch_context.get());
                    }
                }
            ));

            // TODO maybe have a button in this page that lets you run your search entry as a command?
            selection_model.connect_items_changed(clone!(
                #[strong(rename_to=stack)]
                self.stack,
                #[strong(rename_to=search)]
                self.search,
                move |m, _, _, _| {
                    if m.n_items() == 0 && !search.text().is_empty() {
                        stack.set_visible_child_name("empty");
                    } else if stack.visible_child_name().unwrap_or_default() == "empty" {
                        stack.set_visible_child_name("list");
                    }
                }
            ));

            // Wire everything together
            self.list_view.set_model(Some(&selection_model));
            self.list_view.set_factory(Some(&factory));
            self.list_view.remove_css_class("view");
            list_store
        }
    }
}

glib::wrapper! {
    pub struct Launcher(ObjectSubclass<imp::Launcher>)
        @extends gtk::Widget,
        @implements gtk::ConstraintTarget, gtk::Accessible, gtk::Buildable, gtk::Native, gtk::Root, gtk::Actionable;
}

impl Launcher {
    pub fn new(app: &adw::Application) -> Self {
        let l = glib::Object::builder::<Self>().build();
        l.imp().dialog.borrow().init(app);
        l
    }

    pub fn close(&self) {
        self.imp().stack.set_visible_child_name("list");
        self.imp().dialog.borrow().close();
    }

    pub fn open(&self) {
        self.imp()
            .dialog
            .borrow()
            .popup(Position::Align(Align::Center, Align::Center)); // TODO hard coded
        self.imp().search.set_text("");

        // TODO this should be a listener for when the dialog is open
        let search = self.imp().search.clone();
        glib::timeout_add_local(Duration::from_millis(200), move || {
            search.grab_focus();
            ControlFlow::Break
        });

        self.imp().stack.set_visible_child_name("list");
    }

    /// (Re)loads the list of applications.
    pub fn reload(&self) {
        let list_store = self.imp().list_store.get().unwrap();
        list_store.remove_all();
        list_store.extend_from_slice(
            &AppInfo::all()
                .into_iter()
                .filter(|a| a.should_show())
                .collect::<Vec<AppInfo>>(),
        );
    }
}
