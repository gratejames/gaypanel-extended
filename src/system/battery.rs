pub struct BatteryStats {
    pub charge: f32,
    pub is_charging: bool,
}

/// Gets statistics of the first battery found.
/// If it doesn't exist, return None.
pub fn get() -> Option<BatteryStats> {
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
