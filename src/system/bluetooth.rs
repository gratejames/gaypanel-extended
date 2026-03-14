use async_channel::Receiver;
use futures::StreamExt;
use gtk::glib::{self, gobject_ffi::g_signal_handler_block};
use tokio::runtime::Runtime;

pub struct BluetoothStats {
    pub on: bool,
    pub paired_device: Option<String>,
}

// FIXME: A lot of unwraps. I am pretty sure they're guaranteed to be alright, but... we could get errors here, I guess...
/// Returns true if bluetooth is powered on
#[tokio::main(flavor = "current_thread")]
pub async fn get() -> BluetoothStats {
    if let Ok(session) = bluer::Session::new().await
        && let Ok(adapter) = session.default_adapter().await
    {
        get_with_adapter(&adapter).await
    } else {
        BluetoothStats {
            on: false,
            paired_device: None,
        }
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
pub async fn set_enabled(state: bool) {
    if let Ok(session) = bluer::Session::new().await
        && let Ok(adapter) = session.default_adapter().await
    {
        adapter.set_powered(state).await.unwrap();
    }
}

/// Listens for bluetooth events and reports changes through a sender/receiver
/// Oh my god I have a newfound hatred for multithreaded Rust/tokio
pub fn listen() -> Receiver<BluetoothStats> {
    let (tx, rx) = async_channel::bounded(1);
    std::thread::spawn(move || {
        let rt = Runtime::new().unwrap();
        rt.block_on(async move {
            if let Ok(session) = bluer::Session::new().await
                && let Ok(adapter) = session.default_adapter().await
            {
                tokio::spawn(async move {
                    let events = adapter.events().await.unwrap();
                    futures::pin_mut!(events);
                    while let Some(_) = events.next().await {
                        let stats = get_with_adapter(&adapter).await;
                        tx.send_blocking(stats).unwrap();
                    }
                })
                .await
                .unwrap();
            }
        });
    });
    rx
}
