use super::*;

/// NetworkManager/nmrs implementation of Networks
impl Networks {
    pub(super) async fn _init(bus: &Bus<Event>, arx: ActionsReceiver<Action>) {
        let manager = match NetworkManager::new().await {
            Ok(m) => m,
            Err(err) => {
                warn!("Failed to connect to NetworkManager: {err}");
                return;
            }
        };

        *STATE.lock().await = manager.snapshot().await.ok();

        // Spawn event listener
        let ev = {
            let manager = manager.clone();
            let bus = bus.clone();
            tokio::spawn(async move {
                let mut event_stream = match manager.network_events().await {
                    Ok(e) => e,
                    Err(err) => {
                        error!("NetworkManager backend failed to initialize: {err}");
                        return;
                    }
                };

                while let Some(nm_event) = event_stream.next().await {
                    let snapshot = manager.snapshot().await;
                    *STATE.lock().await = snapshot.as_ref().ok().cloned();
                    match Networks::handle(snapshot, nm_event).await {
                        Ok(e) => {
                            for e in e {
                                let _ = bus.send(e);
                            }
                        }
                        Err(e) => warn!("NetworkManager bakend failed to connect over D-Bus: {e}"),
                    }
                }
            })
        };

        // Spawn actions listener
        let ac = tokio::spawn(async move {
            while let Ok(action) = arx.recv().await {
                let _ = match action {
                    Action::Scan => manager.scan_networks(None).await,
                    Action::Radio(r) => manager.set_wireless_enabled(r).await,
                };
            }
        });

        let _ = ev.await;
        let _ = ac.await;
        error!("NetworkManager backend failed unexpectedly");
    }

    pub(super) async fn _state() -> State {
        let snapshot = if let Some(s) = STATE.lock().await.clone() {
            s
        } else if let Ok(nm) = NetworkManager::new().await
            && let Ok(s) = nm.snapshot().await
        {
            s
        } else {
            return State {
                devices: vec![],
                networks: vec![],
            };
        };
        State {
            devices: Networks::devices(&snapshot),
            networks: Networks::networks(&snapshot),
        }
    }

    /// Handles a NetworkManager event.
    async fn handle(
        snapshot: nmrs::Result<NetworkSnapshot>,
        _event: nmrs::Result<NetworkEvent>,
    ) -> nmrs::Result<Vec<Event>> {
        let snapshot = snapshot?;
        // TODO i'm not handling events because when i try it gets fucked. this is a Problem
        Ok(vec![
            Event::Devices(Networks::devices(&snapshot)),
            Event::Networks(Networks::networks(&snapshot)),
        ])
    }

    /// Lists all devices, and converts from nmrs types to our more generic types.
    /// NOTE that in the future, we might have to change our types as per other
    /// implementations (e.g. iwd); I don't know if my types are generic enough or
    /// represent only NetworkManager concepts...
    fn devices(snap: &NetworkSnapshot) -> Vec<Device> {
        snap.wifi_devices
            .iter()
            .map(|d| (d.state.clone(), d.interface.clone(), true))
            .chain(
                snap.wired_devices
                    .iter()
                    .map(|d| (d.state.clone(), d.interface.clone(), false)),
            )
            .flat_map(|d| {
                Some(Device {
                    state: match d.0 {
                        nmrs::DeviceState::Unavailable => DeviceState::Disabled,
                        nmrs::DeviceState::Disconnected => DeviceState::Enabled,
                        nmrs::DeviceState::Activated => DeviceState::Active,
                        nmrs::DeviceState::Prepare
                        | nmrs::DeviceState::Config
                        | nmrs::DeviceState::NeedAuth
                        | nmrs::DeviceState::IpConfig
                        | nmrs::DeviceState::IpCheck
                        | nmrs::DeviceState::Secondaries
                        | nmrs::DeviceState::Deactivating => DeviceState::Loading,
                        _ => return None,
                    },
                    radio: d.2,
                    name: d.1,
                })
            })
            .collect()
    }

    /// Lists all saved networks, access points, etc
    fn networks(snap: &NetworkSnapshot) -> Vec<Network> {
        let eth = snap
            .saved_connections
            .iter()
            .filter(|n| n.connection_type.contains("ethernet"))
            .map(|n| Network::from_saved(n.clone(), Networks::is_active(snap, &n.uuid), None));
        let radio = snap
            .access_points
            .iter()
            .filter(|n| n.ssid != "<Hidden Network>")
            .map(|n| {
                if let Some(conn) = snap.saved_connections.iter().find(|s| {
                    if let nmrs::SettingsSummary::Wifi {
                        ref ssid, ref band, ..
                    } = s.summary
                    {
                        &n.ssid == ssid
                            && match band.clone() {
                                Some(s) if s == "a" => n.frequency_mhz > 5000,
                                Some(_) => n.frequency_mhz <= 5000,
                                _ => true,
                            }
                    } else {
                        false
                    }
                }) {
                    Network::from_saved(
                        conn.clone(),
                        Networks::is_active(snap, &conn.uuid),
                        Some(n.clone()),
                    )
                } else {
                    Network::from_unknown_wireless(n.clone())
                }
            });
        eth.chain(radio).collect()
    }

    fn is_active(snapshot: &NetworkSnapshot, uuid: &str) -> bool {
        snapshot
            .active_connections
            .iter()
            .find(|c| match c {
                nmrs::ActiveConnection::Wired(con) => con.uuid == uuid,
                nmrs::ActiveConnection::Wifi(con) => con.uuid == uuid,
                _ => false,
            })
            .is_some()
    }
}

/// Impls to create a Network from nmrs/NetworkManager structures
impl Network {
    pub fn from_unknown_wireless(net: nmrs::AccessPoint) -> Network {
        Self {
            kind: types::NetworkKind::Wireless {
                ssid: net.ssid,
                band: net.frequency_mhz,
                strength: Some(net.strength),
                //security: net.security,
            },
            ident: types::NetworkIdentity::Unknown,
        }
    }

    pub fn from_saved(
        conn: nmrs::SavedConnection,
        active: bool,
        net: Option<nmrs::AccessPoint>,
    ) -> Network {
        Self {
            kind: if let Some(net) = net {
                types::NetworkKind::Wireless {
                    ssid: net.ssid,
                    band: net.frequency_mhz,
                    strength: Some(net.strength),
                    //security: net.security,
                }
            } else {
                types::NetworkKind::Wired { id: conn.id }
            },
            ident: types::NetworkIdentity::Known {
                uuid: conn.uuid,
                active,
            },
        }
    }
}
