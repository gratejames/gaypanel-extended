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
        let addresses = adapter.device_addresses().await.unwrap();
        let mut name = None;
        for a in addresses {
            let dev = adapter.device(a.clone()).unwrap();
            if dev.is_connected().await.unwrap() {
                name = Some(dev.name().await.unwrap().unwrap_or_default());
            }
        }
        BluetoothStats {
            on: adapter.is_powered().await.unwrap(),
            paired_device: name,
        }
    } else {
        BluetoothStats {
            on: false,
            paired_device: None,
        }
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
