use ppd::PpdProxyBlocking;
use zbus::blocking::Connection;

#[derive(Clone)]
pub enum PowerProfile {
    Battery,
    Balanced,
    Performance,
}

/// Returns the current power profile
pub fn get() -> Option<PowerProfile> {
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
