use crate::{core::Module, ui::components::action_button::ActionButton};

use super::*;

#[derive(Debug, Default, Properties, CompositeTemplate)]
#[template(file = "resources/ui/widgets/controls.blp")]
#[properties(wrapper_type = super::ControlCenter)]
pub struct ControlCenter {
    // Properties
    #[property(get, set)]
    pub dialog: RefCell<ShellDialog>,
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
    pub popover_networks: TemplateChild<ActionButton>,
    #[template_child]
    pub popover_bluetooth: TemplateChild<ActionButton>,
    #[template_child]
    pub popover_ppd: TemplateChild<ActionButton>,
    #[template_child]
    pub popover_rot8: TemplateChild<ActionButton>,
    #[template_child]
    pub popover_catnip: TemplateChild<ActionButton>,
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

impl ControlCenter {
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
        first!(self.indicator_bat, Image).set_icon_name(Some(&icon));
        last!(self.indicator_bat, Label).set_label(&format!("{}%", battery.charge));
        first!(self.popover_battery, Image).set_icon_name(Some(&icon));
        last!(self.popover_battery, Label).set_label(&format!("{}%", battery.charge));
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
        first!(self.indicator_volume, Image).set_icon_name(Some(icon));
        last!(self.indicator_volume, Label)
            .set_label(&format!("{}%", (stats.0.volume * 100.).round()));
        // Show changes
        if *self.highlight_updates.borrow() {
            raise_indicator!(
                self.indicator_volume.clone(),
                Some(last!(self.indicator_volume, gtk::Label).clone()),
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
        first!(self.popover_sound, Image).set_icon_name(Some(icon));
        let slider = last!(self.popover_sound, Scale).clone();
        let rounded = (volume.0.volume * 100.).round() / 100.;
        slider.set_value(rounded);
    }

    /// Update bluetooth indicator
    fn update_bluetooth(&self, state: bluetooth::State) {
        let button = self.popover_bluetooth.clone();
        let indicator = self.indicator_bluetooth.clone();
        let mut icon = "bluetooth-disabled-symbolic";

        // Is there an adapter?
        button.set_visible(!state.adapters.is_empty());

        // Is any adapter powered on?
        let powered = state.adapters.iter().find(|a| a.powered).is_some();
        button.set_active(powered);
        indicator.set_visible(powered);

        if powered {
            // Is there a device paired and connected?
            let connected = state
                .devices
                .iter()
                .filter(|d| d.connected)
                .collect::<Vec<&bluetooth::types::Device>>();

            if connected.is_empty() {
                icon = "bluetooth-disconnected-symbolic";
                button.set_subtitle(None::<String>);
            } else {
                icon = "bluetooth-symbolic";
                button.set_subtitle(Some(format!("{} devices", connected.len())));
            }
        } else {
            button.set_subtitle(None::<String>);
        }

        indicator.set_icon_name(Some(icon));
        button.set_icon_name(Some(icon));
    }

    /// Update network indicator
    fn update_network(&self, state: networks::State) {
        let indicator = self.indicator_networks.clone();
        let button = self.popover_networks.clone();
        let mut icon = None;
        let mut active = false;

        let is_empty = state.devices.is_empty();
        for d in state.devices {
            match d.state {
                networks::types::DeviceState::Active => {
                    active = true;
                    icon = if d.radio {
                        Some("network-wireless-connected-symbolic")
                    } else {
                        Some("network-wired-symbolic")
                    }
                }
                networks::types::DeviceState::Loading => {
                    icon = if d.radio {
                        Some("network-wireless-acquiring-symbolic")
                    } else {
                        Some("network-wired-acquiring-symbolic")
                    };
                    active = true;
                }
                networks::types::DeviceState::Enabled => {
                    icon = if d.radio {
                        Some("network-wireless-offline-symbolic")
                    } else {
                        Some("network-wired-disconnected-symbolic")
                    };
                    button.set_subtitle(None::<&str>);
                }
                networks::types::DeviceState::Disabled => {
                    if icon.is_none() {
                        icon = if d.radio {
                            Some("network-wireless-disabled-symbolic")
                        } else {
                            Some("network-wired-disconnected-symbolic")
                        };
                        button.set_subtitle(None::<&str>);
                    }
                }
            }
        }
        if is_empty {
            button.set_title("Networks");
        }

        for net in state.networks {
            if let networks::types::NetworkIdentity::Known { active: true, .. } = net.ident {
                let name = match net.kind {
                    networks::types::NetworkKind::Wireless { ssid, strength, .. } => {
                        button.set_title("Wi-Fi");
                        icon = strength.map(|s| {
                            if s <= 25 {
                                "network-wireless-signal-weak-symbolic"
                            } else if s <= 50 {
                                "network-wireless-signal-ok-symbolic"
                            } else if s <= 75 {
                                "network-wireless-signal-good-symbolic"
                            } else {
                                "network-wireless-signal-excellent-symbolic"
                            }
                        });
                        ssid
                    }
                    networks::types::NetworkKind::Wired { id } => {
                        button.set_title("Wired");
                        id
                    }
                };
                button.set_subtitle(Some(name.as_str()));
                active = true;
            }
        }

        indicator.set_visible(!is_empty);
        button.set_active(active);

        if icon.is_some() {
            button.set_icon_name(icon);
            indicator.set_icon_name(icon);
        }
    }

    fn update_brightness(&self, brightness: f64) {
        last!(last!(self.indicator_brightness, gtk::Box), Label)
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
        last!(self.popover_brightness, gtk::Scale).set_value(rounded);
    }

    fn update_ppd(&self, profile: Option<PowerProfile>) {
        if let Some(ppd) = profile {
            let (icon, name) = match ppd {
                PowerProfile::Battery => ("power-profile-power-saver-symbolic", "Battery"),
                PowerProfile::Balanced => ("power-profile-balanced-symbolic", "Balanced"),
                PowerProfile::Performance => ("power-profile-performance-symbolic", "Performance"),
            };
            self.popover_ppd.set_icon_name(Some(icon));
            self.popover_ppd.set_subtitle(Some(name));
            self.popover_ppd.set_visible(true);
        } else {
            self.popover_ppd.set_visible(false);
        }
    }
    fn update_catnip(&self, new_state: Option<system::catnip::CatnipStates>) {
        if let Some(new_state) = new_state {
            match new_state {
                system::catnip::CatnipStates::Disabled => {
                    self.popover_catnip.set_icon_name(Some("weather-clear-night-symbolic"));
                    self.popover_catnip.set_subtitle(Some("Disabled"));
                    self.popover_catnip.set_active(false);
                }
                system::catnip::CatnipStates::Enabled => {
                    self.popover_catnip.set_icon_name(Some("weather-clear-symbolic"));
                    self.popover_catnip.set_subtitle(Some("Enabled"));
                    self.popover_catnip.set_active(true);
                }
                system::catnip::CatnipStates::Timer => {
                    self.popover_catnip.set_icon_name(Some("preferences-system-time-symbolic"));
                    self.popover_catnip.set_subtitle(Some("Timer: Unknown duration remaining"));
                    self.popover_catnip.set_active(true);
                }
            }
            self.popover_ppd.set_visible(true);
        } else {
            self.popover_ppd.set_visible(false);
        }
    }

    fn init_sound_scroll(&self) {
        let controller = gtk::EventControllerScroll::new(gtk::EventControllerScrollFlags::VERTICAL);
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

    fn init_listeners(&self) {
        /// Boilerplate to clone self as this and spawn a future to listen to system module events
        macro_rules! listen {
            ($m:ident::$n:ident, $u:ident) => {{
                let this = self.obj().clone();
                let mut rx = system::$m::$n::rx();
                glib::spawn_future_local(async move {
                    while let Ok(stats) = rx.recv().await {
                        this.imp().$u(stats);
                    }
                });
            }};
        }

        /// Boilerplate to populate a widget with information from an async system module get
        macro_rules! init {
            ($m: ident::$n: ident, $u: ident) => {{
                let this = self.obj().clone();
                glib::spawn_future_local(async move {
                    if let Some(stats) = system::$m::$n::get_async().await {
                        this.imp().$u(stats);
                    } else {
                        warn!("SystemControlsWidget failed while fetching initial system stats");
                    }
                });
            }};
        }

        // Sound
        if let Some(sound) = system::sound::VolumeModule::get() {
            self.update_sound(sound);
        }
        listen!(sound::VolumeModule, update_sound);

        // Battery
        if let Some(battery) = system::battery::BatteryModule::get() {
            self.update_battery(battery);
        } else {
            self.indicator_bat.set_visible(false);
            self.popover_battery.parent().unwrap().set_visible(false);
        }
        listen!(battery::BatteryModule, update_battery);

        // Networks
        let this = self.obj().clone();
        let mut rx = networks::Networks::rx();
        glib::spawn_future_local(async move {
            this.imp().update_network(networks::Networks::state().await);
            while rx.recv().await.is_ok() {
                this.imp().update_network(networks::Networks::state().await);
            }
        });

        // Bluetooth
        let this = self.obj().clone();
        let mut rx = bluetooth::Bluetooth::rx();
        glib::spawn_future_local(async move {
            this.imp()
                .update_bluetooth(bluetooth::Bluetooth::state().await);
            while rx.recv().await.is_ok() {
                this.imp()
                    .update_bluetooth(bluetooth::Bluetooth::state().await);
            }
        });

        // Brightness
        self.popover_brightness.set_visible(false);
        init!(brightness::BrightnessModule, update_brightness);
        listen!(brightness::BrightnessModule, update_brightness);

        // Power profiles
        let this = self.obj().clone();
        let mut rx = system::ppd::PpdModule::rx();
        self.update_ppd(system::ppd::PpdModule::get());
        glib::spawn_future_local(async move {
            while let Ok(stats) = rx.recv().await {
                this.imp().update_ppd(Some(stats));
            }
        });
        // rot8
        if let Some(rot8) = system::rot8::Rot8Module::get() {
            let new_rot = !rot8;
            system::rot8::Rot8Module::set(new_rot);
            self.popover_rot8.set_active(new_rot);
            if new_rot {
                self.popover_rot8.set_icon_name(Some("rotation-allowed-symbolic"));
                self.popover_rot8.set_subtitle(Some("Autorotate Enabled"));
            } else {
                self.popover_rot8.set_icon_name(Some("rotation-locked-symbolic"));
                self.popover_rot8.set_subtitle(Some("Rotation Locked"));
            }
        }
        // catnip
        let this = self.obj().clone();
        let mut rx = system::catnip::CatnipModule::rx();
        self.update_catnip(system::catnip::CatnipModule::get());
        glib::spawn_future_local(async move {
            while let Ok(state) = rx.recv().await {
                this.imp().update_catnip(Some(state));
            }
        });

    }
}

#[glib::object_subclass]
impl ObjectSubclass for ControlCenter {
    const NAME: &'static str = "SystemControlsWidget";
    type Type = super::ControlCenter;
    type ParentType = gtk::Box;

    fn class_init(klass: &mut Self::Class) {
        Self::bind_template(klass);
    }

    fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
        obj.init_template();
    }
}

#[glib::derived_properties]
impl ObjectImpl for ControlCenter {
    fn constructed(&self) {
        self.parent_constructed();
        connect::all(self);
        self.init_listeners();
        self.init_sound_scroll();
        init_indicator_revealer!(self.indicator_brightness);

        // Connect popover hide
        // self.popover.borrow().connect_hide(clone!(
        //     #[strong(rename_to=power_button)]
        //     self.popover_power,
        //     #[strong(rename_to=power_revealer)]
        //     self.power_menu_revealer,
        //     move |_popover| {
        //         power_button.set_active(false);
        //         power_revealer.set_reveal_child(false);
        //     }
        // ));
    }

    fn dispatch_properties_changed(&self, p: &[glib::ParamSpec]) {
        for s in p {
            match s.name() {
                "css-classes" => {
                    setup_css!(self);
                }
                "show-battery-percentage" => {
                    last!(self.indicator_bat, gtk::Label)
                        .set_visible(*self.show_battery_percentage.borrow());
                }
                "indicator-spacing" => {
                    if let Some(indicator_box) =
                        self.button.first_child().and_downcast_ref::<gtk::Box>()
                    {
                        indicator_box.set_spacing(*self.indicator_spacing.borrow());
                    }
                }
                "power-menu" => {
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
                            let button = Button::new();
                            button.add_css_class("flat");
                            button.set_action_name(Some("app.command.ask"));
                            button.set_action_target(Some(action));
                            button.set_child(Some(
                                &Label::builder()
                                    .label(&label)
                                    .halign(gtk::Align::Start)
                                    .build(),
                            ));
                            self.power_menu_buttons.append(&button);
                        }
                    }
                }
                "quick-settings" => {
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
                            let button = ActionButton::new();
                            button.set_icon_name(Some(icon_name));
                            button.set_title(label);
                            button.set_action_name(Some("app.command.run"));
                            button.set_action_target(Some(action));
                            button.add_css_class("pill");
                            self.quick_settings_box.append(&button);
                        }
                    }
                }
                _ => (),
            }
        }
    }
}
impl WidgetImpl for ControlCenter {
    fn realize(&self) {
        self.parent_realize();
        dialog_init!(self);
    }
}
impl BoxImpl for ControlCenter {}
