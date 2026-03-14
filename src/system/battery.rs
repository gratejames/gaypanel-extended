use std::time::Duration;

use async_channel::Receiver;
use gtk::gio;

pub struct BatteryStats {
    pub charge: f32,
    pub is_charging: bool,
}

const REFRESH_RATE: u64 = 1000;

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

/// Listens for battery events (e.g. plugged, battery level changed), and reports changes through a sender/receiver
pub fn listen() -> Receiver<BatteryStats> {
    let (tx, rx) = async_channel::bounded(1);
    std::thread::spawn(move || {
        if let Ok(manager) = battery::Manager::new()
            && let Ok(mut batteries) = manager.batteries()
            && let Some(Ok(mut battery)) = batteries.next()
        {
            let mut state = battery.state();
            let mut charge = f32::from(battery.state_of_charge() * 100.).round();
            loop {
                // Refresh
                manager.refresh(&mut battery).unwrap();
                // Check for changes
                let state_new = battery.state();
                let charge_new = f32::from(battery.state_of_charge() * 100.).round();
                if state != state_new || charge != charge_new {
                    state = state_new;
                    charge = charge_new;
                    let tx = tx.clone();
                    gio::spawn_blocking(move || {
                        tx.send_blocking(BatteryStats {
                            is_charging: state == battery::State::Charging,
                            charge: charge,
                        })
                        .unwrap();
                    });
                }
                // Sleep
                std::thread::sleep(Duration::from_millis(REFRESH_RATE));
            }
        }
    });
    rx
}
