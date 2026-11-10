use super::*;

use adw::Application;
use gtk::gio::SimpleAction;
use gtk::glib::Variant;
use gtk::{gio::ActionEntry, glib::VariantTy};

mod global;

#[macro_export]
macro_rules! action {
    ($scope:ident, $group:ident.$name:ident, $type: expr) => {
        ActionEntry::builder(concat!(stringify!($group), ".", stringify!($name)))
            .parameter_type($type)
            .activate(actions::$scope::$group::$name)
            .build()
    };
}

/// Returns all actions that should exist within the context of an adw::Application.
pub(crate) fn all_app() -> Vec<ActionEntry<adw::Application>> {
    vec![
        action!(global, command.run, Some(VariantTy::STRING)),
        action!(global, command.ask, Some(VariantTy::STRING)),
        action!(global, launcher.open, None),
    ]
}
