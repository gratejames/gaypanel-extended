use futures::StreamExt;
use tokio::runtime::Runtime;

use crate::{senders, system::SystemModule};

#[derive(Clone)]
pub struct BluetoothStats {
    pub on: bool,
    pub paired_device: Option<String>,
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
        std::thread::spawn(move || {
            let rt = Runtime::new().unwrap();
            rt.block_on(async move {
                if let Ok(session) = bluer::Session::new().await
                    && let Ok(adapter) = session.default_adapter().await
                {
                    tokio::spawn(async move {
                        let events = adapter.events().await.unwrap();
                        futures::pin_mut!(events);
                        while events.next().await.is_some() {
                            let stats = get_with_adapter(&adapter).await;
                            Self::senders().read().unwrap().iter().for_each(|tx| {
                                tx.send_blocking(stats.clone()).unwrap();
                            });
                        }
                    })
                    .await
                    .unwrap();
                }
            });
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
    let addresses = adapter.device_addresses().await.unwrap();
    let mut name = None;
    for a in addresses {
        let dev = adapter.device(a).unwrap();
        if dev.is_connected().await.unwrap() {
            name = Some(dev.name().await.unwrap().unwrap_or_default());
        }
    }
    BluetoothStats {
        on: adapter.is_powered().await.unwrap(),
        paired_device: name,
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
