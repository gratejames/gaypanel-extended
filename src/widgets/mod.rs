pub mod clock;
pub mod command_button;
pub mod controls;
pub mod dialog;
pub mod launcher;
pub mod mpris;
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

/// setup_css but for boxes of buttons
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

/// gets a list of children as a vec for a box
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

#[macro_export]
macro_rules! f_child {
    ($object: expr, $child_type: ty) => {
        $object
            .first_child()
            .unwrap()
            .dynamic_cast_ref::<$child_type>()
            .unwrap()
    };
}

#[macro_export]
macro_rules! l_child {
    ($object: expr, $child_type: ty) => {
        $object
            .last_child()
            .unwrap()
            .dynamic_cast_ref::<$child_type>()
            .unwrap()
    };
}
