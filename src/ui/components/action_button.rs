use glib::Properties;
use gtk::CompositeTemplate;
use gtk::glib;

use super::*;

mod imp {
    use gtk::StateFlags;

    use super::*;

    #[derive(Debug, Default, Properties, CompositeTemplate)]
    #[template(file = "resources/ui/components/action_button.blp")]
    #[properties(wrapper_type = super::ActionButton)]
    /// An ActionButton is like an Adw::ActionRow, but as a button that can be used anywhere.
    /// Its most common usage is as a quick settings button. It is similar to Adw::ButtonContent,
    /// but contains a title and subtitle, and prefixes/suffixes. It can also be *toggled*.
    pub struct ActionButton {
        #[property(name = "title", type = String, get = Self::get_title, set = Self::set_title)]
        #[property(name = "subtitle", type = String, nullable, get = Self::get_subtitle, set = Self::set_subtitle)]
        #[property(name = "icon-name", type = String, nullable, get = Self::get_icon_name, set = Self::set_icon_name)]
        #[property(name = "active", type = bool, get = Self::get_active, set = Self::set_active)]
        #[property(get, set, default_value = true)]
        pub toggleable: RefCell<bool>,
        #[template_child]
        pub(super) prefixes: TemplateChild<gtk::Box>,
        #[template_child]
        pub image: TemplateChild<gtk::Image>,
        #[template_child(id = "title")]
        pub(super) title_label: TemplateChild<gtk::Label>,
        #[template_child(id = "subtitle")]
        pub(super) subtitle_label: TemplateChild<gtk::Label>,
        #[template_child]
        pub(super) suffixes: TemplateChild<gtk::Box>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for ActionButton {
        const NAME: &'static str = "ActionButton";
        type Type = super::ActionButton;
        type ParentType = gtk::Button;

        fn class_init(klass: &mut Self::Class) {
            Self::bind_template(klass);
        }

        fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
            obj.init_template();
        }
    }

    #[glib::derived_properties]
    impl ObjectImpl for ActionButton {
        fn constructed(&self) {}
    }
    impl WidgetImpl for ActionButton {
        fn realize(&self) {
            self.parent_realize();
        }
    }

    impl ButtonImpl for ActionButton {
        fn clicked(&self) {
            println!("{}", self.toggleable.borrow());
            if *self.toggleable.borrow() {
                self.obj().set_active(!self.obj().active());
            }
            self.parent_clicked()
        }
    }

    impl ActionButton {
        fn get_title(&self) -> String {
            self.title_label.label().into()
        }

        fn set_title(&self, label: &str) {
            self.title_label.set_visible(!label.is_empty());
            self.title_label.set_label(&label);
        }

        fn get_subtitle(&self) -> String {
            self.subtitle_label.label().to_string()
        }

        fn set_subtitle(&self, label: Option<&str>) {
            let label = label.unwrap_or_default();
            self.subtitle_label.set_visible(!label.is_empty());
            self.subtitle_label.set_label(&label);
        }

        fn get_icon_name(&self) -> String {
            self.image
                .icon_name()
                .and_then(|s| Some(s.to_string()))
                .unwrap_or_default()
        }

        fn set_icon_name(&self, icon_name: Option<&str>) {
            self.image.set_visible(icon_name.is_some());
            self.image.set_icon_name(icon_name.as_deref());
        }

        fn get_active(&self) -> bool {
            self.obj().state_flags().contains(StateFlags::CHECKED)
        }

        fn set_active(&self, active: bool) {
            if active {
                self.obj().set_state_flags(StateFlags::CHECKED, true);
            } else {
                self.obj().set_state_flags(StateFlags::empty(), true);
            }
        }
    }
}

glib::wrapper! {
    pub struct ActionButton(ObjectSubclass<imp::ActionButton>)
        @extends gtk::Button,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget, gtk::Actionable, gtk::Widget;
}

impl ActionButton {
    pub fn new() -> Self {
        glib::Object::builder::<Self>().build()
    }

    pub fn add_prefix(&self, widget: &impl IsA<gtk::Widget>) {
        self.imp().prefixes.append(widget);
        self.imp().prefixes.set_visible(true);
    }

    pub fn add_suffix(&self, widget: &impl IsA<gtk::Widget>) {
        self.imp().suffixes.append(widget);
        self.imp().suffixes.set_visible(true);
    }
}
