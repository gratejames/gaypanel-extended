use bluer::{Adapter, Device, Session, SessionEvent};
use futures::StreamExt;

use crate::{
    core::{ActionsReceiver, Bus},
    module, warn,
};

pub mod types;
pub use types::Action;
pub use types::Event;

pub struct Bluetooth;

module!(Bluetooth {
    event: Event,
    action: Action
});

impl Bluetooth {
    async fn _init(bus: &Bus<Event>, arx: ActionsReceiver<Action>) {
        if let Ok(session) = bluer::Session::new().await {
            // Listen for events
            if let Ok(session_events) = session.events().await {
                let session = session.clone();
                let bus = bus.clone();
                tokio::spawn(async move {
                    futures::pin_mut!(session_events);
                    while let Some(event) = session_events.next().await {
                        Bluetooth::session_event(event, &session, &bus);
                    }
                });
            }
            // Listen for actions
            tokio::spawn(async move {
                while let Ok(action) = arx.recv().await {
                    match action {
                        Action::Power {
                            id: Some(id),
                            state,
                        } => {
                            if let Ok(adapter) = session.adapter(&id) {
                                if adapter.set_powered(state).await.is_err() {
                                    warn!("Bluetooth module: Could not power adapter {id}");
                                }
                            } else {
                                warn!("Bluetooth module: Could not find adapter {id}");
                            }
                        }
                        Action::Power { id: None, state } => {
                            if let Ok(adapter) = session.default_adapter().await {
                                adapter.set_powered(state);
                            }
                        }
                    }
                }
            });
        } else {
            warn!("BlueZ connection unavailable. Do you have BlueZ installed?");
        }
    }

    async fn _state() -> Vec<Event> {
        todo!();
    }

    /// Handles a session event, wherein adapters are added/removed.
    async fn session_event(event: SessionEvent, session: &Session, bus: &Bus<Event>) {
        match event {
            bluer::SessionEvent::AdapterAdded(id) => {
                // Spawn an event loop for the adapter
                if let Ok(adapter) = session.adapter(&id)
                    && let Ok(adapter_events) = adapter.events().await
                {
                    let bus = bus.clone();
                    tokio::spawn(async move {
                        futures::pin_mut!(adapter_events);
                        while let Some(event) = adapter_events.next().await {
                            Bluetooth::adapter_event(event, &adapter, &bus);
                        }
                    });
                }
                let _ = bus.send(Event::Adapter {
                    id,
                    event: types::AdapterEvent::Added,
                });
            }
            bluer::SessionEvent::AdapterRemoved(id) => {
                let _ = bus.send(Event::Adapter {
                    id,
                    event: types::AdapterEvent::Removed,
                });
            }
        }
    }

    /// Handles an adapter event, wherein devices are added/removed,
    /// and adapters are powered on/off.
    async fn adapter_event(event: bluer::AdapterEvent, adapter: &Adapter, bus: &Bus<Event>) {
        let id = adapter.name().to_string();
        match event {
            bluer::AdapterEvent::DeviceAdded(address) => {
                // Spawn an event loop for the device
                if let Ok(device) = adapter.device(address)
                    && let Ok(device_events) = device.events().await
                {
                    let bus = bus.clone();
                    tokio::spawn(async move {
                        futures::pin_mut!(device_events);
                        while let Some(event) = device_events.next().await {
                            Bluetooth::device_event(event, &device, &bus);
                        }
                    });
                }
                let _ = bus.send(Event::Device {
                    id: address.to_string(),
                    event: types::DeviceEvent::Added(id),
                });
            }
            bluer::AdapterEvent::DeviceRemoved(address) => {
                let _ = bus.send(Event::Device {
                    id: address.to_string(),
                    event: types::DeviceEvent::Removed(id),
                });
            }
            bluer::AdapterEvent::PropertyChanged(adapter_property) => {
                match adapter_property {
                    bluer::AdapterProperty::Powered(p) => {
                        let _ = bus.send(Event::Adapter {
                            id,
                            event: types::AdapterEvent::Power(p),
                        });
                    }
                    //bluer::AdapterProperty::Discovering(_) => todo!(),
                    _ => {}
                }
            }
        }
    }

    /// Handles a bluetooth device event.
    async fn device_event(event: bluer::DeviceEvent, device: &Device, bus: &Bus<Event>) {
        let id = device.address().to_string();
        let bluer::DeviceEvent::PropertyChanged(property) = event;
        match property {
            bluer::DeviceProperty::Name(name) => {
                let _ = bus.send(Event::Device {
                    id,
                    event: types::DeviceEvent::Named(name),
                });
            }
            bluer::DeviceProperty::Paired(paired) => {
                let _ = bus.send(Event::Device {
                    id,
                    event: types::DeviceEvent::Pair(paired),
                });
            }
            bluer::DeviceProperty::Connected(connected) => {
                let _ = bus.send(Event::Device {
                    id,
                    event: types::DeviceEvent::Connect(connected),
                });
            }
            bluer::DeviceProperty::BatteryPercentage(bat) => {
                let _ = bus.send(Event::Device {
                    id,
                    event: types::DeviceEvent::Battery(bat),
                });
            }
            _ => (),
        }
    }
}
