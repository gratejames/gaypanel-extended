pub mod clock;
pub mod command_button;
pub mod controls;
#[cfg(feature = "niri")]
pub mod niri_workspaces;
pub mod window;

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
        // Connect clicked -> popup
        $self.button.connect_clicked(gtk::glib::clone!(
            #[strong(rename_to = obj)]
            $self.obj(),
            #[strong(rename_to=popover)]
            $self.popover,
            move |_| {
                let size = popover
                    .borrow()
                    .first_child()
                    .unwrap()
                    .size(gtk::Orientation::Horizontal);
                popover
                    .borrow()
                    .set_pointing_to(Some(&gtk::gdk::Rectangle::new(
                        0,
                        0,
                        obj.width(),
                        obj.height(),
                    )));
                popover.borrow().popup();
                println!("{}", size);
            }
        ));
    };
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
