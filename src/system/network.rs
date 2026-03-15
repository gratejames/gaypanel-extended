use async_channel::Receiver;
use gtk::glib;
use nmrs::NetworkManager;
pub struct NetworkStats {
    pub wifi_strength: f32,
    pub wifi_ssid: String,
    pub wifi_connected: bool,
    pub wifi_on: bool,
    pub has_wireless: bool,
    pub eth_connected: bool,
}

/// Gets network connectivity stats (yay)
pub async fn get() -> NetworkStats {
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

/// Toggles WiFi
pub async fn set_wifi_enabled(state: bool) -> Result<(), nmrs::ConnectionError> {
    let nm = NetworkManager::new().await.unwrap();
    nm.set_wifi_enabled(state).await
}

/// Listens for network events and reports changes through a sender/receiver
pub fn listen() -> Receiver<NetworkStats> {
    let (tx, rx) = async_channel::bounded(1);
    glib::MainContext::default().spawn_local(async move {
        let network = NetworkManager::new().await.unwrap();
        network
            .monitor_device_changes(move || {
                let tx = tx.clone();
                glib::MainContext::default().spawn_local(async move {
                    let stats = get().await;
                    gtk::gio::spawn_blocking(move || {
                        tx.send_blocking(stats).unwrap();
                    });
                });
            })
            .await
            .unwrap();
    });
    rx
}
