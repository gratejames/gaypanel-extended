use adw::prelude::*;
use adw::subclass::prelude::*;
use gtk::{CssProvider, gdk::Display, glib::clone};

pub mod application;
pub mod clock;
pub mod command_button;
pub mod dialog;
pub mod launcher;
pub mod mpris;
pub mod system;
pub mod tray;
pub mod window;
pub mod workspaces;

#[macro_export]
macro_rules! setup_popover {
    ($self: expr) => {
        let popover = $self.popover.borrow();
        popover.set_parent(&$self.obj().clone());
        // Connect popover close
        popover.connect_hide(|popover| {
            popover.remove_css_class("open");
        });
        popover.connect_show(|popover| {
            popover.add_css_class("open");
        });
        // Connect close animation
        // Setup close action
        let action_group = gtk::gio::SimpleActionGroup::new();
        action_group.add_action_entries([gtk::gio::ActionEntry::builder("close")
            .parameter_type(None)
            .activate(clone!(
                #[strong]
                popover,
                move |_, _, _| { popover.popdown() }
            ))
            .build()]);
        popover.insert_action_group("popover", Some(&action_group));
        // Connect clicked -> popup
        $self.button.connect_clicked(gtk::glib::clone!(
            #[strong(rename_to = obj)]
            $self.obj(),
            #[strong(rename_to=popover)]
            $self.popover,
            move |_| {
                popover
                    .borrow()
                    .set_pointing_to(Some(&gtk::gdk::Rectangle::new(
                        0,
                        0,
                        obj.width(),
                        obj.height(),
                    )));
                popover.borrow().popup();
            }
        ));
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
        use crate::children;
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
