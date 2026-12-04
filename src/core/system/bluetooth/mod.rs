use bluer::{Adapter, Device, Session, SessionEvent};
use futures::StreamExt;
use tokio::sync::Mutex;

use crate::{
    core::{ActionsReceiver, Bus},
    module, warn,
};

pub mod types;
pub use types::Action;
pub use types::Event;

pub use types::AdapterEvent;
pub use types::DeviceEvent;
pub use types::State;

pub struct Bluetooth;

static STATE: LazyLock<Mutex<State>> = LazyLock::new(|| Mutex::new(Default::default()));

module!(Bluetooth {
    event: Event,
    action: Action,
    state: State
});

impl Bluetooth {
    async fn _init(bus: &Bus<Event>, arx: ActionsReceiver<Action>) {
        if let Ok(session) = bluer::Session::new().await {
            init(&session, bus).await;
            // Listen for events
            if let Ok(session_events) = session.events().await {
                let session = session.clone();
                let bus = bus.clone();
                tokio::spawn(async move {
                    futures::pin_mut!(session_events);
                    while let Some(event) = session_events.next().await {
                        Bluetooth::session_event(event, &session, &bus).await;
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
                                let _ = adapter.set_powered(state).await;
                            }
                        }
                    }
                }
            });
        } else {
            warn!("BlueZ connection unavailable. Do you have BlueZ installed?");
        }
    }

    async fn _state() -> State {
        STATE.lock().await.clone()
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
                            Bluetooth::adapter_event(event, &adapter, &bus).await;
                        }
                    });
                }
                send(
                    bus,
                    Event::Adapter {
                        id,
                        event: types::AdapterEvent::Added,
                    },
                )
                .await;
            }
            bluer::SessionEvent::AdapterRemoved(id) => {
                send(
                    bus,
                    Event::Adapter {
                        id,
                        event: types::AdapterEvent::Removed,
                    },
                )
                .await;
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
                            Bluetooth::device_event(event, &device, &bus).await;
                        }
                    });
                }
                send(
                    bus,
                    Event::Device {
                        id: address.to_string(),
                        event: types::DeviceEvent::Added(id),
                    },
                )
                .await;
            }
            bluer::AdapterEvent::DeviceRemoved(address) => {
                send(
                    bus,
                    Event::Device {
                        id: address.to_string(),
                        event: types::DeviceEvent::Removed(id),
                    },
                )
                .await;
            }
            bluer::AdapterEvent::PropertyChanged(adapter_property) => {
                match adapter_property {
                    bluer::AdapterProperty::Powered(p) => {
                        send(
                            bus,
                            Event::Adapter {
                                id,
                                event: types::AdapterEvent::Power(p),
                            },
                        )
                        .await;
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
                send(
                    bus,
                    Event::Device {
                        id,
                        event: types::DeviceEvent::Named(name),
                    },
                )
                .await;
            }
            bluer::DeviceProperty::Paired(paired) => {
                send(
                    bus,
                    Event::Device {
                        id,
                        event: types::DeviceEvent::Pair(paired),
                    },
                )
                .await;
            }
            bluer::DeviceProperty::Connected(connected) => {
                send(
                    bus,
                    Event::Device {
                        id,
                        event: types::DeviceEvent::Connect(connected),
                    },
                )
                .await;
            }
            bluer::DeviceProperty::BatteryPercentage(bat) => {
                send(
                    bus,
                    Event::Device {
                        id,
                        event: types::DeviceEvent::Battery(bat),
                    },
                )
                .await;
            }
            _ => (),
        }
    }
}

async fn send(bus: &Bus<Event>, event: Event) {
    restate(event.clone()).await;
    let _ = bus.send(event);
}

/// Initializes the state given a bluer::Session. Also listens for events on existing adapters/devices
async fn init(session: &bluer::Session, bus: &Bus<Event>) {
    let mut state = STATE.lock().await;
    // adapters
    if let Ok(names) = session.adapter_names().await {
        for name in names {
            if let Ok(adapter) = session.adapter(&name)
                && let Ok(adapter_events) = adapter.events().await
            {
                let bus = bus.clone();
                state.adapters.push(types::Adapter {
                    name,
                    powered: adapter.is_powered().await.unwrap_or_default(),
                });
                // devices
                if let Ok(addresses) = adapter.device_addresses().await {
                    for addr in addresses {
                        if let Ok(device) = adapter.device(addr)
                            && let Ok(device_events) = device.events().await
                        {
                            let bus = bus.clone();

                            state.devices.push(types::Device {
                                addr: addr.to_string(),
                                name: device
                                    .name()
                                    .await
                                    .unwrap_or_default()
                                    .unwrap_or(addr.to_string()),
                                paired: device.is_paired().await.unwrap_or_default(),
                                connected: device.is_connected().await.unwrap_or_default(),
                                battery: device.battery_percentage().await.unwrap_or_default(),
                            });
                            // listen
                            tokio::spawn(async move {
                                futures::pin_mut!(device_events);
                                while let Some(event) = device_events.next().await {
                                    Bluetooth::device_event(event, &device, &bus).await;
                                }
                            });
                        }
                    }
                }
                // listen
                tokio::spawn(async move {
                    futures::pin_mut!(adapter_events);
                    while let Some(event) = adapter_events.next().await {
                        Bluetooth::adapter_event(event, &adapter, &bus).await;
                    }
                });
            }
        }
    }
}

/// Updates the state given an event. I think I'm so funny don't I
async fn restate(event: Event) {
    let mut state = STATE.lock().await;
    match event {
        Event::Adapter {
            id,
            event: AdapterEvent::Added,
        } => state.adapters.push(types::Adapter {
            name: id,
            powered: false,
        }),
        Event::Adapter { id, event } => {
            if let Some(i) = state.adapters.iter().position(|a| a.name == id) {
                match event {
                    AdapterEvent::Removed => {
                        state.adapters.remove(i);
                    }
                    AdapterEvent::Power(p) => state.adapters[i].powered = p,
                    _ => (),
                }
            }
        }
        Event::Device {
            id,
            event: DeviceEvent::Added(_),
        } => state.devices.push(types::Device {
            addr: id.clone(),
            name: id,
            paired: false,
            connected: false,
            battery: None,
        }),
        Event::Device { id, event } => {
            if let Some(i) = state.devices.iter().position(|d| d.name == id) {
                match event {
                    DeviceEvent::Removed(_) => {
                        state.devices.remove(i);
                    }
                    DeviceEvent::Named(name) => state.devices[i].name = name,
                    DeviceEvent::Pair(p) => state.devices[i].paired = p,
                    DeviceEvent::Connect(c) => state.devices[i].connected = c,
                    DeviceEvent::Battery(b) => state.devices[i].battery = Some(b),
                    _ => (),
                }
            }
        }
    }
}
