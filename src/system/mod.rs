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
    pub eth_connected: bool,
}

/// Gets statistics of the first battery found.
/// If it doesn't exist, return None.
pub fn get_battery() -> Option<BatteryStats> {
    if let Ok(manager) = battery::Manager::new() {
        if let Ok(mut batteries) = manager.batteries() {
            let battery = batteries.nth(0).unwrap().unwrap();
            Some(BatteryStats {
                charge: f32::from(battery.state_of_charge() * 100.).round(),
                is_charging: battery.state() == battery::State::Charging,
            })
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
pub fn get_bluetooth() -> bool {
    let result = Command::new("bluetoothctl").args(["show"]).output();
    if let Ok(output) = result {
        let stdout = String::from_utf8(output.stdout).expect("bluetoothctl failed unexpectedly");
        stdout.contains("Powered: yes")
    } else {
        false
    }
}

// FIXME: this is slow, but nmrs is async. gahhh
// FIXME: add field for if there isn't a wifi card
pub fn get_network() -> NetworkStats {
    let result_show = Command::new("nmcli")
        .args(["-f", "NAME,TYPE", "con", "show", "--active"])
        .output();
    let result_wifi = Command::new("nmcli")
        .args(["-t", "-f", "IN-USE,SSID,SIGNAL", "dev", "wifi", "list"])
        .output();
    if let Ok(output) = result_show {
        let stdout = String::from_utf8(output.stdout).expect("nmcli failed unexpectedly");
        let mut strength = 0.;
        let mut ssid = "N/A".to_string();
        if let Ok(output) = result_wifi {
            let stdout = String::from_utf8(output.stdout).expect("nmcli failed unexpectedly");
            stdout.split("\n").for_each(|line| {
                if line.contains("*") {
                    let fields = line.split(":").collect::<Vec<&str>>();
                    ssid = fields[1].to_string();
                    strength = fields[2].parse::<f32>().unwrap() / 100.;
                }
            });
        }
        NetworkStats {
            wifi_strength: strength,
            wifi_ssid: ssid,
            wifi_connected: stdout.contains("wifi"),
            eth_connected: stdout.contains("ethernet"),
        }
    } else {
        panic!("Failed to get network stats with NetworkManager. Is it installed?")
    }
}
