use super::*;

/// Connects events from each popover widget to actually modify their corresponding system modules.
pub(super) fn all(c: &imp::ControlCenter) {
    connect::bluetooth(c.popover_bluetooth.clone());
    connect::networks(c.popover_networks.clone());
    connect::ppd(c.popover_ppd.clone());
    connect::power(c.popover_power.clone(), c.power_menu_revealer.clone());
    connect::sound(c.popover_sound.clone());
    connect::brightness(c.popover_brightness.clone());
}

fn bluetooth(popover_bluetooth: ToggleButton) {
    let blue_box = first!(popover_bluetooth, gtk::Box).clone();
    popover_bluetooth.connect_clicked(move |button| {
        let active = button.is_active();
        first!(blue_box, gtk::Image).set_icon_name(Some("content-loading-symbolic"));
        gio::spawn_blocking(move || {
            system::bluetooth::BluetoothModule::set(BluetoothStats {
                on: active,
                paired_with: vec![],
            });
        });
    });
}

fn networks(popover_networks: ToggleButton) {
    let net_box = first!(popover_networks, gtk::Box).clone();
    popover_networks.connect_clicked(move |button| {
        let button = button.clone();
        let active = button.is_active();
        first!(net_box, gtk::Image).set_icon_name(Some("content-loading-symbolic"));
        glib::MainContext::default().spawn_local(async move {
            let stats = system::network::NetworkModule::get_async().await.unwrap();
            if stats.has_wireless && !stats.eth_connected {
                system::network::NetworkModule::set_async(NetworkStats {
                    wifi_on: active, // TODO toggle ethernet if not has_wireless/ethernet off
                    ..Default::default()
                })
                .await;
            } else {
                button.set_active(!active);
            }
        });
    });
}

fn ppd(popover_ppd: Button) {
    let ppd_box = first!(popover_ppd, gtk::Box).clone();
    popover_ppd.connect_clicked(move |_| {
        if let Some(ppd) = system::ppd::PpdModule::get() {
            let profile = match ppd {
                PowerProfile::Battery => PowerProfile::Balanced,
                PowerProfile::Balanced => PowerProfile::Performance,
                PowerProfile::Performance => PowerProfile::Battery,
            };
            system::ppd::PpdModule::set(profile);
            first!(ppd_box, gtk::Image).set_icon_name(Some("content-loading-symbolic"));
        }
    });
}

fn power(popover_power: ToggleButton, power_menu_revealer: Revealer) {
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
