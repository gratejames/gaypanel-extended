use futures::StreamExt;

use crate::{
    senders,
    system::{SystemModule, runtime},
};

#[derive(Clone)]
pub struct BluetoothStats {
    pub on: bool,
    pub paired_with: Vec<String>,
}

pub struct BluetoothModule;

impl SystemModule for BluetoothModule {
    type ReturnType = BluetoothStats;

    senders!(BluetoothModule);

    fn get() -> Option<Self::ReturnType> {
        get()
    }

    fn set(t: Self::ReturnType) {
        set_enabled(t.on);
    }

    fn listen() {
        // Gets default adapter and listens. If that adapter is nonexistent or destroyed, sleeps
        runtime().spawn(async move {
            let Ok(session) = bluer::Session::new().await else {
                panic!("BlueZ connection unavailable. Do you have BlueZ installed?")
            };
            loop {
                // Get default adapter
                if let Ok(adapter) = session.default_adapter().await {
                    let events = adapter.events().await.unwrap();
                    futures::pin_mut!(events);
                    while events.next().await.is_some() {
                        let stats = get_with_adapter(&adapter).await;
                        let senders = Self::senders().read().unwrap().clone();
                        for ref tx in senders.iter() {
                            tx.send(stats.clone()).await.unwrap();
                        }
                    }
                }
                // If there is none or it is destroyed, wait until there is an adapter
                let senders = Self::senders().read().unwrap().clone();
                for ref tx in senders.iter() {
                    tx.send(BluetoothStats {
                        on: false,
                        paired_with: vec![],
                    })
                    .await
                    .unwrap();
                }
                {
                    let events = session.events().await.unwrap();
                    futures::pin_mut!(events);
                    while let Some(event) = events.next().await {
                        match event {
                            bluer::SessionEvent::AdapterAdded(_) => break,
                            _ => (),
                        }
                    }
                }
            }
        });
    }
}

#[tokio::main(flavor = "current_thread")]
async fn get() -> Option<BluetoothStats> {
    if let Ok(session) = bluer::Session::new().await
        && let Ok(adapter) = session.default_adapter().await
    {
        Some(get_with_adapter(&adapter).await)
    } else {
        None
    }
}

async fn get_with_adapter(adapter: &bluer::Adapter) -> BluetoothStats {
    let addresses = adapter.device_addresses().await.unwrap(); // List of known devices
    let mut paired_with = vec![];
    for a in addresses {
        if let Ok(dev) = adapter.device(a)
            && dev.is_connected().await.unwrap()
        {
            paired_with.push(dev.name().await.unwrap().unwrap_or_default());
        }
    }
    BluetoothStats {
        on: adapter.is_powered().await.unwrap(),
        paired_with,
    }
}

//TODO async? wait for this to finish???
/// Toggles bluetooth
#[tokio::main(flavor = "current_thread")]
async fn set_enabled(state: bool) {
    if let Ok(session) = bluer::Session::new().await
        && let Ok(adapter) = session.default_adapter().await
    {
        adapter.set_powered(state).await.unwrap();
    }
}
