use tokio::sync::broadcast::{Receiver, Sender};

pub mod battery;
pub mod bluetooth;
pub mod brightness;
pub mod networks;
pub mod ppd;
pub mod rot8;
pub mod catnip;
pub mod sound;

#[macro_export]
macro_rules! bus {
    ($s: ty) => {
        fn bus() -> &'static tokio::sync::broadcast::Sender<Self::ReturnType> {
            use std::sync::OnceLock;
            use tokio::sync::broadcast::*;
            static BUS: OnceLock<Sender<<$s as SystemModule>::ReturnType>> = OnceLock::new();
            BUS.get_or_init(|| {
                let (tx, rx) = tokio::sync::broadcast::channel(32);
                drop(rx);
                tx
            })
        }
    };
}

pub trait SystemModule {
    type ReturnType;

    fn bus() -> &'static Sender<Self::ReturnType>;
    fn get() -> Option<Self::ReturnType>;
    fn set(_: Self::ReturnType);
    fn init();
    fn rx() -> Receiver<Self::ReturnType>
    where
        <Self as SystemModule>::ReturnType: 'static,
    {
        Self::bus().subscribe()
    }
    // Async variants of get/set (optional)
    async fn get_async() -> Option<Self::ReturnType> {
        Self::get()
    }
    async fn set_async(_: Self::ReturnType) {}
}

use crate::core::{Module, RUNTIME};

pub use bluetooth::Bluetooth;
pub use networks::Networks;

pub fn init() {
    RUNTIME.spawn(async {
        Networks::init().await;
    });
    RUNTIME.spawn(async {
        Bluetooth::init().await;
    });
}
