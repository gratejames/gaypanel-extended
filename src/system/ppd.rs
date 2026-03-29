use futures::StreamExt;
use ppd::{PpdProxy, PpdProxyBlocking};
use tokio::runtime::Runtime;
use zbus::Connection;

use crate::{senders, system::SystemModule};

#[derive(Copy, Clone, Debug)]
pub enum PowerProfile {
    Battery,
    Balanced,
    Performance,
}

pub struct PpdModule;

impl SystemModule for PpdModule {
    type ReturnType = PowerProfile;

    senders!(PpdModule);

    fn get() -> Option<Self::ReturnType> {
        if let Ok(connection) = zbus::blocking::Connection::system()
            && let Ok(proxy) = PpdProxyBlocking::new(&connection)
            && let Ok(profile) = proxy.active_profile()
        {
            // Get current profile
            match profile.as_str() {
                "performance" => Some(PowerProfile::Performance),
                "balanced" => Some(PowerProfile::Balanced),
                "power-saver" => Some(PowerProfile::Battery),
                _ => None,
            }
        } else {
            None
        }
    }

    /// Sets (attempts to set) power profile
    fn set(profile: Self::ReturnType) {
        gtk::gio::spawn_blocking(move || {
            if let Ok(connection) = zbus::blocking::Connection::system()
                && let Ok(proxy) = PpdProxyBlocking::new(&connection)
            {
                let string = match profile {
                    PowerProfile::Battery => "power-saver",
                    PowerProfile::Balanced => "balanced",
                    PowerProfile::Performance => "performance",
                };
                proxy.set_active_profile(string.to_string()).unwrap();
            }
        });
    }

    fn listen() {
        std::thread::spawn(move || {
            let rt = Runtime::new().unwrap();
            rt.block_on(async move {
                if let Ok(connection) = Connection::system().await
                    && let Ok(proxy) = PpdProxy::new(&connection).await
                {
                    let stream = proxy.receive_active_profile_changed().await;
                    futures::pin_mut!(stream);
                    while let Some(profile) = stream.next().await {
                        // Get current profile
                        let profile = match profile.get().await.unwrap().as_str() {
                            "performance" => PowerProfile::Performance,
                            "balanced" => PowerProfile::Balanced,
                            "power-saver" => PowerProfile::Battery,
                            _ => panic!("Could not determine PPD state"),
                        };
                        Self::senders().read().unwrap().iter().for_each(|tx| {
                            tx.send_blocking(profile).unwrap();
                        });
                    }
                }
            });
        });
    }
}
