use async_channel::Receiver;
use futures::StreamExt;
use ppd::{PpdProxy, PpdProxyBlocking};
use tokio::runtime::Runtime;
use zbus::Connection;

#[derive(Clone)]
pub enum PowerProfile {
    Battery,
    Balanced,
    Performance,
}

/// Returns the current power profile
pub fn get() -> Option<PowerProfile> {
    if let Ok(connection) = zbus::blocking::Connection::system()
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

/// Sets (attempts to set) power profile
pub fn set_power_profile(profile: PowerProfile) {
    gtk::gio::spawn_blocking(move || {
        if let Ok(connection) = zbus::blocking::Connection::system()
            && let Ok(proxy) = PpdProxyBlocking::new(&connection)
        {
            let string = match profile {
                PowerProfile::Battery => "power-saver",
                PowerProfile::Balanced => "balanced",
                PowerProfile::Performance => "performance",
            };
            proxy.set_active_profile(string.to_string()).unwrap();
        }
    });
}

/// Listens for PPD events and reports changes through a sender/receiver
pub fn listen() -> Receiver<Option<PowerProfile>> {
    let (tx, rx) = async_channel::bounded(1);
    std::thread::spawn(move || {
        let rt = Runtime::new().unwrap();
        rt.block_on(async move {
            if let Ok(connection) = Connection::system().await
                && let Ok(proxy) = PpdProxy::new(&connection).await
            {
                let stream = proxy.receive_active_profile_changed().await;
                futures::pin_mut!(stream);
                while let Some(profile) = stream.next().await {
                    // Get current profile
                    let profile = match profile.get().await.unwrap().as_str() {
                        "performance" => Some(PowerProfile::Performance),
                        "balanced" => Some(PowerProfile::Balanced),
                        "power-saver" => Some(PowerProfile::Battery),
                        _ => None,
                    };
                    tx.send_blocking(profile).unwrap();
                }
            }
        });
    });
    rx
}
