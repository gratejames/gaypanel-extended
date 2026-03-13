use std::process::Command;

use nmrs::NetworkManager;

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
    pub has_wireless: bool,
    pub eth_connected: bool,
}

pub struct BluetoothStats {
    pub on: bool,
    pub paired: bool,
    pub paired_name: String,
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
                volume: stdout[8..11].parse::<f32>().unwrap(),
                muted: stdout.contains("[MUTED]"),
            })
        } else {
            None
        };
        (
            VolumeStats {
                volume: stdout[8..11].parse::<f32>().unwrap(),
                muted: stdout.contains("[MUTED]"),
            },
            source,
        )
    } else {
        panic!("Failed to get device volume with WirePlumber (wpctl). Is it installed?")
    }
}

// FIXME: contain stats, including if bluetooth is paired. need to charge a device first lol
/// Returns true if bluetooth is powered on
pub fn get_bluetooth() -> BluetoothStats {
    let result_on = Command::new("bluetoothctl").args(["show"]).output();
    let result_paired = Command::new("bluetoothctl")
        .args(["devices", "Connected"])
        .output();
    let on = if let Ok(output) = result_on {
        let stdout = String::from_utf8(output.stdout).expect("bluetoothctl failed unexpectedly");
        stdout.contains("Powered: yes")
    } else {
        false
    };
    let (paired, name) = if let Ok(output) = result_paired {
        let stdout = String::from_utf8(output.stdout).expect("bluetoothctl failed unexpectedly");
        (
            stdout.contains("Device"),
            if stdout.len() > 25 {
                stdout[25..].to_string().replace("\n", "")
            } else {
                "".to_string()
            },
        )
    } else {
        (false, "".to_string())
    };
    BluetoothStats {
        on,
        paired,
        paired_name: name,
    }
}

/// Gets network connectivity stats (yay)
pub async fn get_network() -> NetworkStats {
    let network = NetworkManager::new().await.unwrap();
    let mut stats = NetworkStats {
        wifi_strength: 0.,
        wifi_ssid: "N/A".to_string(),
        wifi_connected: false,
        has_wireless: false,
        eth_connected: false,
    };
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
