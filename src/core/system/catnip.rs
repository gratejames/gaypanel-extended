use futures::StreamExt;
use crate::{bus, system::SystemModule};
use crate::core::RUNTIME;

use zbus::{proxy, Connection};

#[proxy(
    default_service = "org.gratejames.catnip",
    interface = "org.gratejames.catnip",
    default_path = "/org/gratejames/catnip"
)]
trait Catnip {
    async fn start_timer(&self, seconds: u32) -> zbus::Result<()>;

    async fn enable(&self) -> zbus::Result<()>;

    async fn disable(&self) -> zbus::Result<()>;

    async fn get_state(&self) -> zbus::Result<u8>;

    async fn get_time_remaining(&self) -> zbus::Result<u64>;

    #[zbus(signal)]
    async fn state_changed(&self, next_state: u8) -> zbus::Result<()>;
}

#[derive(Copy, Clone, Debug)]
pub enum CatnipStates {
    Disabled = 1,
    Enabled = 2,
    Timer = 3,
}
impl CatnipStates {
    fn from_int(val: u8) -> CatnipStates {
        match val {
            2 => CatnipStates::Enabled,
            3 => CatnipStates::Timer,
            _ => CatnipStates::Disabled,
        }
    }
    fn as_int(&self) -> u8 {
        *self as u8
    }
}

pub struct CatnipModule;

impl SystemModule for CatnipModule {
    type ReturnType = CatnipStates;

    bus!(CatnipModule);

    fn get() -> Option<Self::ReturnType> {
        if let Ok(connection) = zbus::blocking::Connection::session()
            && let Ok(proxy) = CatnipProxyBlocking::new(&connection)
            && let Ok(state) = proxy.get_state()
        {
            Some(CatnipStates::from_int(state))
        } else {
            None
        }
    }

    fn set(new_value: Self::ReturnType) {
        gtk::gio::spawn_blocking(move || {
            if let Ok(connection) = zbus::blocking::Connection::session()
                && let Ok(mut proxy) = CatnipProxyBlocking::new(&connection)
            {
                match new_value {
                    CatnipStates::Disabled => proxy.disable(),
                    CatnipStates::Enabled => proxy.enable(),
                    CatnipStates::Timer => proxy.start_timer(30),
                }.expect("Failed to communicate with catnip dbus");
            }
        });
    }

    fn init() {
        RUNTIME.spawn(async move {
            if let Ok(connection) = Connection::session().await
                && let Ok(proxy) = CatnipProxy::new(&connection).await
            {
                let stream = proxy.receive_state_changed().await.unwrap();
                futures::pin_mut!(stream);
                while let Some(next) = stream.next().await {
                    // Get current profile
                    let next_state = next.args().unwrap().next_state;
                    // println!("Bus next state: {:?}", next_state);
                    let _ = Self::bus().send(CatnipStates::from_int(next_state));
                }
            }
        });
    }
}
