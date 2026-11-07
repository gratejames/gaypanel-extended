use adw::prelude::*;
use adw::subclass::prelude::*;
use glib::Properties;
use gtk::glib;
use gtk::{CompositeTemplate, TemplateChild, gio};
use std::cell::RefCell;

use gtk::glib::clone;

use crate::{
    f_child, l_child, setup_popover,
    system::{
        self, battery::BatteryStats, bluetooth::BluetoothStats, network::NetworkStats,
        ppd::PowerProfile,
    },
};

const VOLUME_SCROLL_STEP: f64 = 0.05;

mod imp {
    use crate::{
        setup_css,
        system::{SystemModule, sound::VolumeStats},
        widgets::command_button::CommandButton,
    };
    use glib::{ControlFlow, SourceId, closure_local};
    use gtk::{Image, Label, gio::MenuModel};

    use super::*;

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
            if let Some(old) =
                $t.borrow_mut()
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
            if let Some(old) =
                $t.borrow_mut()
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

    #[derive(Debug, Default, Properties, CompositeTemplate)]
    #[template(file = "resources/ui/widgets/controls.blp")]
    #[properties(wrapper_type = super::SystemControlsWidget)]
    pub struct SystemControlsWidget {
        // Properties
        #[property(get, set)]
        pub popover: RefCell<gtk::Popover>,
        #[property(get, set)]
        pub show_battery_percentage: RefCell<bool>,
        #[property(get, set)]
        pub highlight_updates: RefCell<bool>,
        #[property(get, set)]
        pub power_menu: RefCell<Option<MenuModel>>,
        #[property(get, set)]
        pub quick_settings: RefCell<Option<MenuModel>>,
        #[property(get, set)]
        pub indicator_spacing: RefCell<i32>,

        // Children
        #[template_child]
        pub button: TemplateChild<gtk::Button>,
        #[template_child]
        pub indicator_bat: TemplateChild<gtk::Box>,
        #[template_child]
        pub indicator_volume: TemplateChild<gtk::Box>,
        #[template_child]
        pub indicator_mic: TemplateChild<gtk::Image>,
        #[template_child]
        pub indicator_brightness: TemplateChild<spikeadw::revealer::Revealer>,
        #[template_child]
        pub indicator_bluetooth: TemplateChild<gtk::Image>,
        #[template_child]
        pub indicator_networks: TemplateChild<gtk::Image>,
        // Popover indicators
        #[template_child]
        pub quick_settings_box: TemplateChild<gtk::FlowBox>,
        #[template_child]
        pub popover_battery: TemplateChild<gtk::Box>,
        #[template_child]
        pub popover_sound: TemplateChild<gtk::Box>,
        #[template_child]
        pub popover_brightness: TemplateChild<gtk::Box>,
        #[template_child]
        pub popover_networks: TemplateChild<gtk::ToggleButton>,
        #[template_child]
        pub popover_bluetooth: TemplateChild<gtk::ToggleButton>,
        #[template_child]
        pub popover_ppd: TemplateChild<gtk::Button>,
        #[template_child]
        pub popover_power: TemplateChild<gtk::ToggleButton>,
        #[template_child]
        pub power_menu_revealer: TemplateChild<gtk::Revealer>,
        #[template_child]
        pub power_menu_buttons: TemplateChild<gtk::Box>,

        // Variables
        pub osd_timer_sound: RefCell<Option<SourceId>>,
        pub osd_timer_brightness: RefCell<Option<SourceId>>,
    }

    impl SystemControlsWidget {
        fn connect_bluetooth(&self) {
            let blue_box = f_child!(self.popover_bluetooth, gtk::Box).clone();
            self.popover_bluetooth.connect_clicked(move |button| {
                let active = button.is_active();
                f_child!(blue_box, gtk::Image).set_icon_name(Some("content-loading-symbolic"));
                gio::spawn_blocking(move || {
                    system::bluetooth::BluetoothModule::set(BluetoothStats {
                        on: active,
                        paired_with: vec![],
                    });
                });
            });
        }

        fn connect_networks(&self) {
            let net_box = f_child!(self.popover_networks, gtk::Box).clone();
            self.popover_networks.connect_clicked(move |button| {
                let button = button.clone();
                let active = button.is_active();
                f_child!(net_box, gtk::Image).set_icon_name(Some("content-loading-symbolic"));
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

        fn connect_ppd(&self) {
            let ppd_box = f_child!(self.popover_ppd, gtk::Box).clone();
            self.popover_ppd.connect_clicked(move |_| {
                if let Some(ppd) = system::ppd::PpdModule::get() {
                    let profile = match ppd {
                        PowerProfile::Battery => PowerProfile::Balanced,
                        PowerProfile::Balanced => PowerProfile::Performance,
                        PowerProfile::Performance => PowerProfile::Battery,
                    };
                    system::ppd::PpdModule::set(profile);
                    f_child!(ppd_box, gtk::Image).set_icon_name(Some("content-loading-symbolic"));
                }
            });
        }

        fn connect_power(&self) {
            self.popover_power.connect_clicked(clone!(
                #[strong(rename_to=power_menu_revealer)]
                self.power_menu_revealer,
                move |_| {
                    power_menu_revealer.set_reveal_child(!power_menu_revealer.reveals_child());
                }
            ));
        }

        fn connect_sound(&self) {
            // Preventing floating point weirdness by clamping percentages. seriously intel wtf were (are) you smoking
            l_child!(self.popover_sound, gtk::Scale).set_round_digits(2);
            l_child!(self.popover_sound, gtk::Scale).connect_change_value(move |_, _, value| {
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

        fn connect_brightness(&self) {
            // Preventing floating point weirdness by clamping percentages. seriously intel wtf were (are) you smoking
            l_child!(self.popover_brightness, gtk::Scale).set_round_digits(2);
            l_child!(self.popover_brightness, gtk::Scale).connect_change_value(|_, _, value| {
                let value = (value * 100.).round() / 100.;
                glib::spawn_future_local(async move {
                    system::brightness::BrightnessModule::set_async(value).await;
                });
                glib::Propagation::Proceed
            });
        }

        fn connect_all(&self) {
            self.connect_bluetooth();
            self.connect_networks();
            self.connect_ppd();
            self.connect_power();
            self.connect_sound();
            self.connect_brightness();
        }

        /// Updates battery indicator
        fn update_battery(&self, battery: BatteryStats) {
            self.indicator_bat.set_visible(true);
            self.popover_battery.parent().unwrap().set_visible(true);
            // Icon
            let mut icon = format!("battery-level-{}0", (battery.charge / 10.).round())
                .replace("level-100", "full")
                .replace("level-00", "empty");
            if battery.is_charging {
                icon += "-charging";
            }
            icon += "-symbolic";
            // Icon
            self.indicator_bat
                .first_child()
                .unwrap()
                .dynamic_cast_ref::<gtk::Image>()
                .unwrap()
                .set_icon_name(Some(&icon));
            // Label
            self.indicator_bat
                .last_child()
                .unwrap()
                .dynamic_cast_ref::<gtk::Label>()
                .unwrap()
                .set_label(&format!("{}%", battery.charge));
            // Icon - Popover
            self.popover_battery
                .first_child()
                .unwrap()
                .dynamic_cast_ref::<gtk::Image>()
                .unwrap()
                .set_icon_name(Some(&icon));
            // Label - Popover
            self.popover_battery
                .last_child()
                .unwrap()
                .dynamic_cast_ref::<gtk::Label>()
                .unwrap()
                .set_label(&format!("{}%", battery.charge));
        }

        /// Updates sound indicators
        fn update_sound(&self, stats: (VolumeStats, Option<VolumeStats>)) {
            let volume = stats;
            let icon = if volume.0.muted || volume.0.volume == 0. {
                "audio-volume-muted-symbolic"
            } else if volume.0.volume <= 0.3 {
                "audio-volume-low-symbolic"
            } else if volume.0.volume <= 0.6 {
                "audio-volume-medium-symbolic"
            } else if volume.0.volume <= 1.0 {
                "audio-volume-high-symbolic"
            } else {
                "audio-volume-overamplified-symbolic"
            };
            f_child!(self.indicator_volume, gtk::Image).set_icon_name(Some(icon));
            l_child!(self.indicator_volume, gtk::Label)
                .set_label(&format!("{}%", (stats.0.volume * 100.).round()));
            // Show changes
            if *self.highlight_updates.borrow() {
                raise_indicator!(
                    self.indicator_volume.clone(),
                    Some(l_child!(self.indicator_volume, gtk::Label).clone()),
                    &self.osd_timer_sound
                );
            }
            // TODO hide if mic is not in use
            if let Some(mic) = volume.1 {
                self.indicator_mic.set_visible(mic.in_use);
                self.indicator_mic
                    .set_icon_name(Some(if mic.muted || mic.volume == 0. {
                        "microphone-disabled-symbolic"
                    } else if mic.volume <= 0.3 {
                        "microphone-sensitivity-low-symbolic"
                    } else if mic.volume <= 0.6 {
                        "microphone-sensitivity-medium-symbolic"
                    } else {
                        "microphone-sensitivity-high-symbolic"
                    }));
            } else {
                self.indicator_mic.set_visible(false);
            }
            // Popover indicators
            f_child!(self.popover_sound, gtk::Image).set_icon_name(Some(icon));
            let slider = l_child!(self.popover_sound, gtk::Scale).clone();
            let rounded = (volume.0.volume * 100.).round() / 100.;
            slider.set_value(rounded);
        }

        /// Update bluetooth indicator
        fn update_bluetooth(&self, bluetooth: BluetoothStats) {
            let popover_box = f_child!(self.popover_bluetooth, gtk::Box).clone();
            let popover_bluetooth = self.popover_bluetooth.clone();
            let indicator_bluetooth = self.indicator_bluetooth.clone();
            let is_paired = !bluetooth.paired_with.is_empty();
            let icon = if is_paired {
                "bluetooth-symbolic"
            } else if bluetooth.on {
                "bluetooth-disconnected-symbolic"
            } else {
                "bluetooth-disabled-symbolic"
            };
            indicator_bluetooth.set_visible(bluetooth.on);
            indicator_bluetooth.set_icon_name(Some(icon));
            popover_bluetooth.set_active(bluetooth.on);
            f_child!(popover_box, gtk::Image).set_icon_name(Some(icon));
            l_child!(l_child!(popover_box, gtk::Box), gtk::Label).set_visible(is_paired);
            if is_paired {
                l_child!(l_child!(popover_box, gtk::Box), gtk::Label).set_label(&if bluetooth
                    .paired_with
                    .len()
                    > 1
                {
                    format!("{} devices", bluetooth.paired_with.len())
                } else {
                    bluetooth.paired_with[0].clone()
                });
            }
        }

        /// Update network indicator
        fn update_network(&self, network: NetworkStats) {
            let indicator = self.indicator_networks.clone();
            let popover_networks = self.popover_networks.clone();
            let popover_networks_box = f_child!(popover_networks, gtk::Box).clone();
            indicator.set_visible(network.wifi_on | network.eth_connected);
            popover_networks.set_active(network.wifi_on | network.eth_connected);
            l_child!(l_child!(popover_networks_box, gtk::Box), gtk::Label).set_visible(false); // Hide secondary label
            let icon = if network.eth_connected {
                f_child!(l_child!(popover_networks_box, gtk::Box), gtk::Label).set_label("Wired");
                "network-wired-symbolic"
            } else if network.has_wireless || network.wifi_on {
                if network.wifi_connected {
                    f_child!(l_child!(popover_networks_box, gtk::Box), gtk::Label)
                        .set_label("Wi-Fi");
                    l_child!(l_child!(popover_networks_box, gtk::Box), gtk::Label)
                        .set_label(&network.wifi_ssid);
                    l_child!(l_child!(popover_networks_box, gtk::Box), gtk::Label)
                        .set_visible(true);
                    if network.wifi_strength <= 0.25 {
                        "network-wireless-signal-weak-symbolic"
                    } else if network.wifi_strength <= 0.5 {
                        "network-wireless-signal-ok-symbolic"
                    } else if network.wifi_strength <= 0.75 {
                        "network-wireless-signal-good-symbolic"
                    } else {
                        "network-wireless-signal-excellent-symbolic"
                    }
                } else if network.wifi_on {
                    "network-wireless-offline-symbolic"
                } else {
                    "network-wireless-disabled-symbolic"
                }
            } else {
                "network-wired-disconnected-symbolic"
            };
            indicator.set_icon_name(Some(icon));
            f_child!(popover_networks_box, gtk::Image).set_icon_name(Some(icon));
        }

        fn update_brightness(&self, brightness: f64) {
            l_child!(l_child!(self.indicator_brightness, gtk::Box), gtk::Label)
                .set_label(&format!("{}%", (brightness * 100.).round()));
            // Show changes
            if *self.highlight_updates.borrow() {
                raise_indicator!(
                    self.indicator_brightness.clone(),
                    &self.osd_timer_brightness
                );
            }

            // Popover Indicators
            self.popover_brightness.set_visible(true);
            // Preventing floating point weirdness by clamping percentages. seriously intel wtf were (are) you smoking
            let rounded = (brightness * 100.).round() / 100.;
            l_child!(self.popover_brightness, gtk::Scale).set_value(rounded);
        }

        fn update_ppd(&self, profile: Option<PowerProfile>) {
            let popover_box = f_child!(self.popover_ppd, gtk::Box).clone();
            if let Some(ppd) = profile {
                let (icon, name) = match ppd {
                    PowerProfile::Battery => ("power-profile-power-saver-symbolic", "Battery"),
                    PowerProfile::Balanced => ("power-profile-balanced-symbolic", "Balanced"),
                    PowerProfile::Performance => {
                        ("power-profile-performance-symbolic", "Performance")
                    }
                };
                f_child!(popover_box, gtk::Image).set_icon_name(Some(icon));
                l_child!(l_child!(popover_box, gtk::Box), gtk::Label).set_visible(true);
                l_child!(l_child!(popover_box, gtk::Box), gtk::Label).set_label(name);
                self.popover_ppd.set_visible(true);
            } else {
                self.popover_ppd.set_visible(false);
            }
        }

        fn init_sound_scroll(&self) {
            let controller =
                gtk::EventControllerScroll::new(gtk::EventControllerScrollFlags::VERTICAL);
            controller.connect_scroll(|_, _, b| {
                glib::spawn_future_local(async move {
                    let sound = (system::sound::VolumeModule::get().unwrap().0.volume
                        - b.signum() * VOLUME_SCROLL_STEP)
                        .clamp(0., 1.);
                    system::sound::VolumeModule::set((
                        VolumeStats {
                            volume: sound,
                            ..VolumeStats::default()
                        },
                        None,
                    ));
                });
                glib::Propagation::Proceed
            });
            self.indicator_volume.add_controller(controller.clone());
        }

        fn init_update_timer(&self) {
            // Setup volume
            let this = glib::clone::Downgrade::downgrade(&self);
            let rx = system::sound::VolumeModule::rx();
            self.update_sound(system::sound::VolumeModule::get().unwrap());
            glib::spawn_future_local(async move {
                while let Ok(stats) = rx.recv().await {
                    if let Some(this) = this.upgrade() {
                        this.update_sound(stats);
                    };
                }
            });

            // Update battery only on changes
            let this = glib::clone::Downgrade::downgrade(&self);
            let rx = system::battery::BatteryModule::rx();
            if let Some(battery) = system::battery::BatteryModule::get() {
                self.update_battery(battery);
            } else {
                self.indicator_bat.set_visible(false);
                self.popover_battery.parent().unwrap().set_visible(false);
            }
            glib::spawn_future_local(async move {
                while let Ok(stats) = rx.recv().await {
                    if let Some(a) = this.upgrade() {
                        a.update_battery(stats);
                    };
                }
            });

            // Update network only on changes
            let this = glib::clone::Downgrade::downgrade(&self);
            let rx = system::network::NetworkModule::rx();
            glib::MainContext::default().spawn_local(async move {
                if let Some(a) = this.upgrade() {
                    a.update_network(system::network::NetworkModule::get_async().await.unwrap());
                }
            });
            let this = glib::clone::Downgrade::downgrade(&self);
            glib::spawn_future_local(async move {
                while let Ok(stats) = rx.recv().await {
                    if let Some(a) = this.upgrade() {
                        a.update_network(stats);
                    };
                }
            });

            // Update bluetooth only on changes
            let this = glib::clone::Downgrade::downgrade(&self);
            let rx = system::bluetooth::BluetoothModule::rx();
            if let Some(blue) = system::bluetooth::BluetoothModule::get() {
                self.update_bluetooth(blue);
            } else {
                // FIXME deal with adapters you can plug in and unplug. this only works for built in adapters. i need it to automatically hide when pluggable adapters disconnect
                self.indicator_bluetooth.set_visible(false);
                self.popover_bluetooth.parent().unwrap().set_visible(false);
            }
            glib::spawn_future_local(async move {
                while let Ok(stats) = rx.recv().await {
                    if let Some(a) = this.upgrade() {
                        a.update_bluetooth(stats);
                    };
                }
            });

            // Update ppd only on changes
            let this = glib::clone::Downgrade::downgrade(&self);
            let rx = system::ppd::PpdModule::rx();
            self.update_ppd(system::ppd::PpdModule::get());
            glib::spawn_future_local(async move {
                while let Ok(stats) = rx.recv().await {
                    if let Some(a) = this.upgrade() {
                        a.update_ppd(Some(stats));
                    }
                }
            });

            // Update brightness only on changes
            let this = glib::clone::Downgrade::downgrade(&self);
            let rx = system::brightness::BrightnessModule::rx();
            self.popover_brightness.set_visible(false);
            glib::MainContext::default().spawn_local(async move {
                if let Some(a) = this.upgrade()
                    && let Some(brightness) =
                        system::brightness::BrightnessModule::get_async().await
                {
                    a.update_brightness(brightness);
                }
            });
            let this = glib::clone::Downgrade::downgrade(&self);
            glib::spawn_future_local(async move {
                while let Ok(stats) = rx.recv().await {
                    if let Some(a) = this.upgrade() {
                        a.update_brightness(stats);
                    };
                }
            });
        }
    }

    #[glib::object_subclass]
    impl ObjectSubclass for SystemControlsWidget {
        const NAME: &'static str = "SystemControlsWidget";
        type Type = super::SystemControlsWidget;
        type ParentType = gtk::Box;

        fn class_init(klass: &mut Self::Class) {
            Self::bind_template(klass);
        }

        fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
            obj.init_template();
        }
    }

    #[glib::derived_properties]
    impl ObjectImpl for SystemControlsWidget {
        fn constructed(&self) {
            self.parent_constructed();
            self.connect_all();
            self.init_update_timer();
            self.init_sound_scroll();
            init_indicator_revealer!(self.indicator_brightness);
            setup_popover!(self);
            // Connect popover hide
            self.popover.borrow().connect_hide(clone!(
                #[strong(rename_to=power_button)]
                self.popover_power,
                #[strong(rename_to=power_revealer)]
                self.power_menu_revealer,
                move |_popover| {
                    power_button.set_active(false);
                    power_revealer.set_reveal_child(false);
                }
            ));
        }

        fn dispatch_properties_changed(&self, p: &[glib::ParamSpec]) {
            for s in p {
                if s.name() == "css-classes" {
                    setup_css!(self);
                }
                if s.name() == "show-battery-percentage" {
                    l_child!(self.indicator_bat, gtk::Label)
                        .set_visible(*self.show_battery_percentage.borrow());
                }
                if s.name() == "indicator-spacing"
                    && let Some(indicator_box) =
                        self.button.first_child().and_downcast_ref::<gtk::Box>()
                {
                    indicator_box.set_spacing(*self.indicator_spacing.borrow());
                }
                if s.name() == "power-menu" {
                    // Remove children in power_menu_buttons
                    while let Some(child) = self.power_menu_buttons.last_child() {
                        self.power_menu_buttons.remove(&child)
                    }

                    // Populate power menu buttons
                    if let Some(ref power_menu) = *self.power_menu.borrow() {
                        for i in 0..power_menu.n_items() {
                            let iter = power_menu.iterate_item_attributes(i);
                            let mut action = String::new();
                            let mut label = String::new();
                            // Read attributes
                            while let Some((string, variant)) = iter.next() {
                                let variant = variant.get::<String>().unwrap();
                                match string.to_string().as_str() {
                                    "action" => {
                                        action = variant;
                                    }
                                    "label" => {
                                        label = variant;
                                    }
                                    _ => (),
                                }
                            }
                            // Create a CommandButton
                            let button = CommandButton::new();
                            button.add_css_class("flat");
                            button.set_confirm(true);
                            button.set_child(Some(
                                &Label::builder()
                                    .label(&label)
                                    .halign(gtk::Align::Start)
                                    .build(),
                            ));
                            button.set_command(action);
                            self.power_menu_buttons.append(&button);
                        }
                    }
                }
                if s.name() == "quick-settings" {
                    // Populate additional quick settings buttons
                    if let Some(ref quick_settings) = *self.quick_settings.borrow() {
                        for i in 0..quick_settings.n_items() {
                            let iter = quick_settings.iterate_item_attributes(i);
                            let mut action = String::new();
                            let mut label = String::new();
                            let mut icon_name = "application-x-addon-symbolic".to_string();
                            // Read attributes
                            while let Some((string, variant)) = iter.next() {
                                let variant = variant.get::<String>().unwrap();
                                match string.to_string().as_str() {
                                    "action" => {
                                        action = variant;
                                    }
                                    "label" => {
                                        label = variant;
                                    }
                                    "icon" => {
                                        icon_name = variant;
                                    }
                                    _ => (),
                                }
                            }
                            // Create a quick settings commandbutton
                            let button = CommandButton::new();
                            let container = gtk::Box::new(gtk::Orientation::Horizontal, 12);
                            container.append(&Image::from_icon_name(&icon_name));
                            container.append(
                                &Label::builder()
                                    .halign(gtk::Align::Start)
                                    .label(label)
                                    .build(),
                            );
                            button.set_child(Some(&container));
                            button.add_css_class("pill");
                            button.set_command(action);
                            self.quick_settings_box.append(&button);
                        }
                    }
                }
            }
        }
    }
    impl WidgetImpl for SystemControlsWidget {}
    impl BoxImpl for SystemControlsWidget {}
}

glib::wrapper! {
    pub struct SystemControlsWidget(ObjectSubclass<imp::SystemControlsWidget>)
        @extends gtk::Box, gtk::Widget,
        @implements  gtk::ConstraintTarget, gtk::Accessible, gtk::Buildable;
}
