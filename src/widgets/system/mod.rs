use adw::prelude::*;
use adw::subclass::prelude::*;
use glib::Properties;
use gtk::glib;
use gtk::{CompositeTemplate, TemplateChild, gio};
use std::cell::RefCell;

use glib::{ControlFlow, SourceId, closure_local};
use gtk::glib::clone;
use gtk::{Button, Image, Label, Revealer, Scale, ToggleButton, gio::MenuModel};

use crate::{
    first, last, setup_css, setup_popover,
    system::{
        self, battery::BatteryStats, bluetooth::BluetoothStats, network::NetworkStats,
        ppd::PowerProfile,
    },
    system::{SystemModule, sound::VolumeStats},
    widgets::command_button::CommandButton,
};

/// Adds an `important` class to a widget for 500 milliseconds, before hiding it. This is to indicate that it's been updated.
/// Label l is an Option that can optionally include a label, that will only show/hide with the `important` CSS class.
macro_rules! raise_indicator {
    ($r:expr, $t:expr) => {
        let revealer = $r;
        revealer.set_visible(true);
        if !revealer.reveals_child() {
            revealer.set_reveals_child(true);
        }
        // Remove old timers/set new timer
        if let Some(old) = $t
            .borrow_mut()
            .replace(glib::timeout_add_seconds_local(1, move || {
                revealer.set_reveals_child(false);
                ControlFlow::Break
            }))
        {
            if let Some(source) = glib::MainContext::default().find_source_by_id(&old) {
                source.destroy()
            }
        }
    };

    ($i:expr, $l:expr, $t:expr) => {
        let indicator = $i;
        let label = $l;
        // Set "important" class
        $i.add_css_class("important");
        if let Some(ref label) = label {
            label.set_visible(true);
        }
        // Remove old timers/set new timer
        if let Some(old) = $t
            .borrow_mut()
            .replace(glib::timeout_add_seconds_local(1, move || {
                indicator.remove_css_class("important");
                if let Some(ref label) = label {
                    label.set_visible(false);
                }
                ControlFlow::Break
            }))
        {
            if let Some(source) = glib::MainContext::default().find_source_by_id(&old) {
                source.destroy()
            }
        }
    };
}

macro_rules! init_indicator_revealer {
    ($r:expr) => {
        $r.set_transitions_in(&[
            spikeadw::revealer::TransitionType::SlideRight(100),
            spikeadw::revealer::TransitionType::Crossfade(100),
        ]);
        $r.set_transitions_out(&[
            spikeadw::revealer::TransitionType::SlideRight(100),
            spikeadw::revealer::TransitionType::Crossfade(100),
        ]);
        $r.connect_closure(
            "child-revealed",
            true,
            closure_local!(move |r: spikeadw::revealer::Revealer| {
                r.set_visible(r.reveals_child());
            }),
        );
    };
}

const VOLUME_SCROLL_STEP: f64 = 0.05;

mod connect;
mod imp;

glib::wrapper! {
    pub struct ControlCenter(ObjectSubclass<imp::ControlCenter>)
        @extends gtk::Box, gtk::Widget,
        @implements  gtk::ConstraintTarget, gtk::Accessible, gtk::Buildable;
}
