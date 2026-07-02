use futures::StreamExt;
use gtk::glib;
use nmrs::{ActiveConnection, ActiveConnectionState, NetworkManager, NetworkSnapshot};

use crate::{senders, system::SystemModule};

#[derive(Clone, Default)]
pub struct NetworkStats {
    pub wifi_strength: f32,
    pub wifi_ssid: String,
    pub wifi_connected: bool,
    pub wifi_on: bool,
    pub has_wireless: bool,
    pub eth_connected: bool,
}

pub struct NetworkModule;

impl NetworkModule {
    fn stats_from_snapshot(snapshot: NetworkSnapshot) -> NetworkStats {
        let mut stats = NetworkStats {
            wifi_strength: 0.,
            wifi_ssid: "N/A".to_string(),
            wifi_connected: false,
            wifi_on: snapshot.wifi.enabled && snapshot.wifi.hardware_enabled,
            has_wireless: snapshot.wifi.present,
            eth_connected: false,
        };

        for connection in snapshot.active_connections {
            match connection {
                ActiveConnection::Wired(wired)
                    if wired.state == ActiveConnectionState::Activated =>
                {
                    stats.eth_connected = true;
                }
                ActiveConnection::Wifi(wifi) if wifi.state == ActiveConnectionState::Activated => {
                    stats.wifi_ssid = wifi.ssid;
                    stats.wifi_strength = f32::from(wifi.strength.unwrap_or(0)) / 100.;
                    stats.wifi_connected = true;
                }
                _ => {}
            }
        }

        stats
    }

    async fn send_current_stats(network: &NetworkManager) {
        let Some(stats) = network
            .snapshot()
            .await
            .map(Self::stats_from_snapshot)
            .inspect_err(|err| eprintln!("Failed to read network state: {err}"))
            .ok()
        else {
            return;
        };

        gtk::gio::spawn_blocking(move || {
            Self::senders().read().unwrap().iter().for_each(|tx| {
                if let Err(err) = tx.send_blocking(stats.clone()) {
                    eprintln!("Failed to send network state: {err}");
                }
            });
        });
    }
}

impl SystemModule for NetworkModule {
    type ReturnType = NetworkStats;

    senders!(NetworkModule);

    fn get() -> Option<Self::ReturnType> {
        unreachable!("Use NetworkModule::get_async() instead.");
    }

    fn set(_: Self::ReturnType) {
        unreachable!("Use NetworkModule::set_async() instead.");
    }

    async fn get_async() -> Option<Self::ReturnType> {
        let network = NetworkManager::new()
            .await
            .inspect_err(|err| eprintln!("Failed to connect to NetworkManager: {err}"))
            .ok()?;
        network
            .snapshot()
            .await
            .map(Self::stats_from_snapshot)
            .inspect_err(|err| eprintln!("Failed to read network state: {err}"))
            .ok()
    }

    async fn set_async(t: Self::ReturnType) {
        let Some(nm) = NetworkManager::new()
            .await
            .inspect_err(|err| eprintln!("Failed to connect to NetworkManager: {err}"))
            .ok()
        else {
            return;
        };

        if let Err(err) = nm.set_wireless_enabled(t.wifi_on).await {
            eprintln!("Failed to set Wi-Fi state: {err}");
        }
    }

    fn listen() {
        glib::MainContext::default().spawn_local(async move {
            let Ok(network) = NetworkManager::new().await.inspect_err(|err| {
                eprintln!("Failed to connect to NetworkManager: {err}");
            }) else {
                return;
            };

            Self::send_current_stats(&network).await;

            let Ok(mut events) = network.network_events().await.inspect_err(|err| {
                eprintln!("Failed to monitor network state: {err}");
            }) else {
                return;
            };

            while let Some(event) = events.next().await {
                if let Err(err) = event {
                    eprintln!("Network monitor event failed: {err}");
                    continue;
                }

                Self::send_current_stats(&network).await;
            }
        });
    }
}
