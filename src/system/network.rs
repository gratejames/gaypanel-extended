use async_channel::Receiver;
use gtk::glib;
use nmrs::NetworkManager;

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
        Some(stats)
    }

    async fn set_async(t: Self::ReturnType) {
        let state = t.wifi_on;
        let nm = NetworkManager::new().await.unwrap();
        nm.set_wifi_enabled(state).await.unwrap();
    }

    fn listen() {
        glib::MainContext::default().spawn_local(async move {
            let network = NetworkManager::new().await.unwrap();
            network
                .monitor_device_changes(move || {
                    glib::MainContext::default().spawn_local(async move {
                        let stats = Self::get_async().await.unwrap();
                        gtk::gio::spawn_blocking(move || {
                            Self::senders().read().unwrap().iter().for_each(|tx| {
                                tx.send_blocking(stats.clone()).unwrap();
                            });
                        });
                    });
                })
                .await
                .unwrap();
        });
    }
}
