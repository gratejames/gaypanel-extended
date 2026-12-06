use crate::{bus, system::SystemModule};
use crate::core::RUNTIME;

use zbus::{proxy, Connection};

#[proxy(
    default_service = "org.gratejames.rot8",
    interface = "org.gratejames.rot8",
    default_path = "/org/gratejames/rot8"
)]
trait Rot8 {
    #[zbus(property)]
    fn set_enabled_state(&mut self, state: bool) -> zbus::Result<()> {
        self.current_state.store(state, Ordering::Relaxed);
    }
    #[zbus(property)]
    fn enabled_state(&self) -> zbus::Result<bool> {
        self.current_state.load(Ordering::Relaxed)
    }
}


pub struct Rot8Module;

impl SystemModule for Rot8Module {
    type ReturnType = bool;

    bus!(Rot8Module);

    fn get() -> Option<Self::ReturnType> {
        if let Ok(connection) = zbus::blocking::Connection::session()
            && let Ok(proxy) = Rot8ProxyBlocking::new(&connection)
            && let Ok(profile) = proxy.enabled_state()
        {
            // Get current profile
            // println!("Got value {}", profile);
            Some(profile)
        } else {
            None
        }
    }

    fn set(new_value: Self::ReturnType) {
        gtk::gio::spawn_blocking(move || {
            if let Ok(connection) = zbus::blocking::Connection::session()
                && let Ok(mut proxy) = Rot8ProxyBlocking::new(&connection)
            {
                // println!("Set value {}", new_value);
                proxy.set_enabled_state(new_value).unwrap();
            }
        });
    }

    fn init() {
        RUNTIME.spawn(async move {
            if let Ok(connection) = Connection::session().await
                && let Ok(proxy) = Rot8Proxy::new(&connection).await
            {
                let current = proxy.enabled_state().await;
                if let Ok(item) = current {
                    let _ = Self::bus().send(item);
                }
            }
        });
    }
}
