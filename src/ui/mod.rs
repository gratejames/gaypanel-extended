use adw::prelude::*;
use adw::subclass::prelude::*;
use gtk::{
    Align, CssProvider, GestureClick, Widget,
    gdk::Display,
    glib::{self, Propagation, clone},
};
use gtk4_layer_shell::{Edge, Layer, LayerShell};
use spikeadw::revealer::*;
use std::cell::{OnceCell, RefCell};

use crate::warn;

pub mod actions;
pub mod application;
pub mod components;
pub mod dialog;
pub mod panel;
pub mod widgets;

#[macro_export]
macro_rules! dialog_init {
    ($self: expr) => {
        use $crate::ui::*;
        let dialog = $self.dialog.borrow().clone();
        let window = $self
            .obj()
            .root()
            .and_downcast::<panel::panel::Panel>()
            .unwrap();
        dialog.init(
            &window
                .application()
                .and_downcast::<adw::Application>()
                .unwrap(),
        );
        $self.button.connect_clicked(move |_| {
            dialog.toggle(dialog::base::Position::Align(Align::End, Align::Start));
        });
    };
}

/// Propagates CSS changes from widgets (essentially button containers) to their button children.
#[macro_export]
macro_rules! setup_css {
    ($self: expr) => {
        for class in ["pill", "flat"] {
            if $self.obj().has_css_class(class) {
                $self.button.add_css_class(class);
            } else {
                $self.button.remove_css_class(class);
            }
        }
    };
}

/// setup_css, but for widget that are boxes containing any number of children
#[macro_export]
macro_rules! setup_css_box {
    ($self: expr) => {
        use $crate::children;
        for child in children!($self.obj()) {
            for class in ["pill", "flat"] {
                if $self.obj().has_css_class(class) {
                    child.add_css_class(class);
                } else {
                    child.remove_css_class(class);
                }
            }
        }
    };
}

/// Gets a list of children as a vec for a box
#[macro_export]
macro_rules! children {
    ($self: expr) => {{
        let mut child = $self.first_child();
        let mut out = vec![];
        while let Some(child_inner) = child {
            out.push(child_inner.clone());
            child = child_inner.next_sibling();
        }
        out
    }};
}

/// Returns the first child for a widget casted to a type. Useful when you are 1000% certain about the structure of some widget
#[macro_export]
macro_rules! first {
    ($object: expr, $child_type: ty) => {
        $object
            .first_child()
            .and_downcast_ref::<$child_type>()
            .unwrap()
    };
}

/// Returns the last child for a widget casted to a type. Useful when you are 1000% certain about the structure of some widget
#[macro_export]
macro_rules! last {
    ($object: expr, $child_type: ty) => {
        $object
            .last_child()
            .and_downcast_ref::<$child_type>()
            .unwrap()
    };
}

/// Creates a new CSS provider
pub(super) fn css_provider() -> CssProvider {
    let provider = CssProvider::new();
    let mgr = adw::StyleManager::default();
    gtk::style_context_add_provider_for_display(
        &Display::default().expect("Could not connect to a display."),
        &provider,
        gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
    );
    mgr.connect_dark_notify(clone!(
        #[strong(rename_to=prov)]
        provider,
        move |mgr| {
            prov.set_prefers_color_scheme(if mgr.is_dark() {
                gtk::InterfaceColorScheme::Dark
            } else {
                gtk::InterfaceColorScheme::Light
            })
        }
    ));
    provider.set_prefers_color_scheme(if mgr.is_dark() {
        gtk::InterfaceColorScheme::Dark
    } else {
        gtk::InterfaceColorScheme::Light
    });
    provider
}
