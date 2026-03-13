use std::process::Command;

use nmrs::NetworkManager;
use ppd::PpdProxyBlocking;
use zbus::blocking::Connection;

/// NOTE (writing this down somewhere)
/// always prefer running a command to adding another rust dependency. why? cause like. if that command comes with the dependency
/// (for instance wpcli with wireplumber, bluetoothctl with bluez), using it directly removes headache of having to use a complicated
/// Rust crate, plus makes compiling much easier. yay

pub struct BatteryStats {
    pub charge: f32,
    pub is_charging: bool,
}

pub struct VolumeStats {
    pub volume: f32,
    pub muted: bool,
}

pub struct NetworkStats {
    pub wifi_strength: f32,
    pub wifi_ssid: String,
    pub wifi_connected: bool,
    pub wifi_on: bool,
    pub has_wireless: bool,
    pub eth_connected: bool,
}

pub struct BluetoothStats {
    pub on: bool,
    pub paired_device: Option<String>,
}

#[derive(Clone)]
pub enum PowerProfile {
    Battery,
    Balanced,
    Performance,
}

/// Gets statistics of the first battery found.
/// If it doesn't exist, return None.
pub fn get_battery() -> Option<BatteryStats> {
    if let Ok(manager) = battery::Manager::new() {
        if let Ok(mut batteries) = manager.batteries() {
            // This should get the first battery (aka same behavior as old batteries.nth(0))
            match batteries.next() {
                Some(Ok(battery)) => Some(BatteryStats {
                    charge: f32::from(battery.state_of_charge() * 100.).round(),
                    is_charging: battery.state() == battery::State::Charging,
                }),
                Some(Err(_e)) => None, // I guess this error could be handled but I dont see the point of that rn
                None => None,          // No battery found
            }
        } else {
            None
        }
    } else {
        None
    }
}

/// Returns the volume of the default sink
pub fn get_volume() -> (VolumeStats, Option<VolumeStats>) {
    let result_sink = Command::new("wpctl")
        .args(["get-volume", "@DEFAULT_AUDIO_SINK@"])
        .output();
    let result_source = Command::new("wpctl")
        .args(["get-volume", "@DEFAULT_AUDIO_SOURCE@"])
        .output();
    if let Ok(output) = result_sink {
        let stdout = String::from_utf8(output.stdout).expect("wpctl failed unexpectedly");
        let source = if let Ok(output_source) = result_source {
            let stdout =
                String::from_utf8(output_source.stdout).expect("wpctl failed unexpectedly");
            Some(VolumeStats {
                volume: stdout[8..12].parse::<f32>().unwrap(),
                muted: stdout.contains("[MUTED]"),
            })
        } else {
            None
        };
        (
            VolumeStats {
                volume: stdout[8..12].parse::<f32>().unwrap(),
                muted: stdout.contains("[MUTED]"),
            },
            source,
        )
    } else {
        panic!("Failed to get device volume with WirePlumber (wpctl). Is it installed?")
    }
}

// FIXME: A lot of unwraps. I am pretty sure they're guaranteed to be alright, but... we could get errors here, I guess...
/// Returns true if bluetooth is powered on
#[tokio::main(flavor = "current_thread")]
pub async fn get_bluetooth() -> BluetoothStats {
    if let Ok(session) = bluer::Session::new().await
        && let Ok(adapter) = session.default_adapter().await
    {
        let addresses = adapter.device_addresses().await.unwrap();
        let mut name = None;
        for a in addresses {
            let dev = adapter.device(a.clone()).unwrap();
            if dev.is_connected().await.unwrap() {
                name = Some(dev.name().await.unwrap().unwrap_or_default());
            }
        }
        BluetoothStats {
            on: adapter.is_powered().await.unwrap(),
            paired_device: name,
        }
    } else {
        BluetoothStats {
            on: false,
            paired_device: None,
        }
    }
}

/// Gets network connectivity stats (yay)
pub async fn get_network() -> NetworkStats {
    let network = NetworkManager::new().await.unwrap();
    let mut stats = NetworkStats {
        wifi_strength: 0.,
        wifi_ssid: "N/A".to_string(),
        wifi_connected: false,
        wifi_on: false,
        has_wireless: false,
        eth_connected: false,
    };
    if let Ok(wifi_on) = network.wifi_enabled().await {
        stats.wifi_on = wifi_on;
    }
    if let Ok(Some(network)) = network.current_network().await {
        stats.wifi_ssid = network.ssid;
        stats.wifi_strength = f32::from(network.strength.unwrap()) / 100.;
        stats.wifi_connected = true;
    }
    if let Ok(devices) = network.list_devices().await {
        for dev in devices {
            if dev.is_wireless() {
                stats.has_wireless = true;
            }
            if dev.is_wired() && dev.state == nmrs::DeviceState::Activated {
                stats.eth_connected = true;
            }
        }
    }
    stats
}

/// Returns Some(brightness) if brightnessctl is found and returns a value, otherwise None
pub fn get_brightness() -> Option<f32> {
    let result_get = Command::new("brightnessctl").args(["get"]).output();
    let result_max = Command::new("brightnessctl").args(["max"]).output();
    if let Ok(output_get) = result_get
        && let Ok(output_max) = result_max
    {
        let get = String::from_utf8(output_get.stdout)
            .expect("brightnessctl failed unexpectedly")
            .trim_end()
            .parse::<f32>();
        let max = String::from_utf8(output_max.stdout)
            .expect("brightnessctl failed unexpectedly")
            .trim_end()
            .parse::<f32>();
        if let Ok(get) = get
            && let Ok(max) = max
        {
            Some(get / max)
        } else {
            None
        }
    } else {
        None
    }
}

/// Returns the current power profile
pub fn get_power_profile() -> Option<PowerProfile> {
    if let Ok(connection) = Connection::system()
        && let Ok(proxy) = PpdProxyBlocking::new(&connection)
        && let Ok(profile) = proxy.active_profile()
    {
        // Get current profile
        match profile.as_str() {
            "performance" => Some(PowerProfile::Performance),
            "balanced" => Some(PowerProfile::Balanced),
            "power-saver" => Some(PowerProfile::Battery),
            _ => None,
        }
    } else {
        None
    }
}

//TODO async? wait for this to finish???
/// Toggles bluetooth
#[tokio::main(flavor = "current_thread")]
pub async fn set_bluetooth(state: bool) {
    if let Ok(session) = bluer::Session::new().await
        && let Ok(adapter) = session.default_adapter().await
    {
        adapter.set_powered(state).await.unwrap();
    }
}

/// Toggles WiFi
pub async fn set_wifi(state: bool) -> Result<(), nmrs::ConnectionError> {
    let nm = NetworkManager::new().await.unwrap();
    nm.set_wifi_enabled(state).await
}

//TODO async?
/// Sets (attempts to set) power profile
pub fn set_power_profile(profile: PowerProfile) {
    if let Ok(connection) = Connection::system()
        && let Ok(proxy) = PpdProxyBlocking::new(&connection)
    {
        let string = match profile {
            PowerProfile::Battery => "power-saver",
            PowerProfile::Balanced => "balanced",
            PowerProfile::Performance => "performance",
        };
        proxy.set_active_profile(string.to_string()).unwrap();
    }
}

/// Sets the volume of the main sink
pub fn set_volume_out(vol: f64) {
    Command::new("wpctl")
        .args(["set-volume", "@DEFAULT_AUDIO_SINK@", &vol.to_string()])
        .spawn()
        .unwrap();
}

/// Sets brightness
pub fn set_brightness(val: f64) {
    Command::new("brightnessctl")
        .args(["set", &format!("{}%", val * 100.)])
        .spawn()
        .unwrap();
}
