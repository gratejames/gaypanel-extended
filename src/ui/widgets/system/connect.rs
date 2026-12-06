use crate::{
    core::{Module, system::networks},
    ui::components::action_button::ActionButton,
};

use super::*;

/// Connects events from each popover widget to actually modify their corresponding system modules.
pub(super) fn all(c: &imp::ControlCenter) {
    connect::bluetooth(c.popover_bluetooth.clone());
    connect::networks(c.popover_networks.clone());
    connect::ppd(c.popover_ppd.clone());
    connect::rot8(c.popover_rot8.clone());
    connect::catnip(c.popover_catnip.clone());
    connect::power(c.popover_power.clone(), c.power_menu_revealer.clone());
    connect::sound(c.popover_sound.clone());
    connect::brightness(c.popover_brightness.clone());
}

fn bluetooth(popover_bluetooth: ActionButton) {
    popover_bluetooth.connect_clicked(move |button| {
        let active = button.active();
        button.set_icon_name(Some("content-loading-symbolic"));
        glib::spawn_future(async move {
            system::bluetooth::Bluetooth::act(system::bluetooth::Action::Power {
                id: None,
                state: active,
            })
            .await;
        });
    });
}

fn networks(popover_networks: ActionButton) {
    popover_networks.connect_clicked(move |button| {
        let button = button.clone();
        let active = button.active();
        button.set_icon_name(Some("content-loading-symbolic"));
        glib::MainContext::default().spawn_local(async move {
            networks::Networks::act(networks::Action::Radio(active)).await;
        });
    });
}

fn ppd(popover_ppd: ActionButton) {
    popover_ppd.connect_clicked(move |btn| {
        if let Some(ppd) = system::ppd::PpdModule::get() {
            let profile = match ppd {
                PowerProfile::Battery => PowerProfile::Balanced,
                PowerProfile::Balanced => PowerProfile::Performance,
                PowerProfile::Performance => PowerProfile::Battery,
            };
            system::ppd::PpdModule::set(profile);
            btn.set_icon_name(Some("content-loading-symbolic"));
        }
    });
}

fn rot8(popover_rot8: ActionButton) {
    popover_rot8.connect_clicked(move |btn| {
        if let Some(rot8) = system::rot8::Rot8Module::get() {
            let new_rot = !rot8;
            system::rot8::Rot8Module::set(new_rot);
            btn.set_active(new_rot);
            if new_rot {
                btn.set_icon_name(Some("rotation-allowed-symbolic"));
                btn.set_subtitle(Some("Autorotate Enabled"));
            } else {
                btn.set_icon_name(Some("rotation-locked-symbolic"));
                btn.set_subtitle(Some("Rotation Locked"));
            }
        }
    });
}
fn catnip(popover_catnip: ActionButton) {
    popover_catnip.connect_clicked(move |btn| {
        if let Some(catnip) = system::catnip::CatnipModule::get() {
            let new_state = match catnip {
                system::catnip::CatnipStates::Disabled => system::catnip::CatnipStates::Enabled,
                _ => system::catnip::CatnipStates::Disabled,
            };
            system::catnip::CatnipModule::set(new_state);
            btn.set_icon_name(Some("content-loading-symbolic"));
            println!("{:?}", new_state);
            // match new_state {
            //     system::catnip::CatnipStates::Disabled => {
            //         btn.set_icon_name(Some("weather-clear-night-symbolic"));
            //         btn.set_subtitle(Some("Disabled"));
            //         btn.set_active(false);
            //     }
            //     system::catnip::CatnipStates::Enabled => {
            //         btn.set_icon_name(Some("weather-clear-symbolic"));
            //         btn.set_subtitle(Some("Enabled"));
            //         btn.set_active(true);
            //     }
            //     system::catnip::CatnipStates::Timer => {
            //         btn.set_icon_name(Some("preferences-system-time-symbolic"));
            //         btn.set_subtitle(Some("Timer: Unknown duration remaining"));
            //         btn.set_active(true);
            //     }
            // }
        }
    });
}

fn power(popover_power: ToggleButton, power_menu_revealer: gtk::Revealer) {
    popover_power.connect_clicked(clone!(
        #[strong]
        power_menu_revealer,
        move |_| {
            power_menu_revealer.set_reveal_child(!power_menu_revealer.reveals_child());
        }
    ));
}

fn sound(popover_sound: gtk::Box) {
    // Preventing floating point weirdness by clamping percentages. seriously intel wtf were (are) you smoking
    last!(popover_sound, gtk::Scale).set_round_digits(2);
    last!(popover_sound, gtk::Scale).connect_change_value(move |_, _, value| {
        let value = (value * 100.).round() / 100.;
        system::sound::VolumeModule::set((
            VolumeStats {
                volume: value,
                ..VolumeStats::default()
            },
            None,
        ));
        glib::Propagation::Proceed
    });
}

fn brightness(popover_brightness: gtk::Box) {
    // Preventing floating point weirdness by clamping percentages. seriously intel wtf were (are) you smoking
    last!(popover_brightness, gtk::Scale).set_round_digits(2);
    last!(popover_brightness, gtk::Scale).connect_change_value(|_, _, value| {
        let value = (value * 100.).round() / 100.;
        glib::spawn_future_local(async move {
            system::brightness::BrightnessModule::set_async(value).await;
        });
        glib::Propagation::Proceed
    });
}
