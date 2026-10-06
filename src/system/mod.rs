use std::sync::RwLock;

use async_channel::{Receiver, Sender};
use std::sync::OnceLock;
use tokio::runtime::Runtime;

pub mod battery;
pub mod bluetooth;
pub mod brightness;
pub mod network;
pub mod ppd;
pub mod sound;

#[macro_export]
macro_rules! senders {
    ($self_t: ty) => {
        fn senders() -> &'static std::sync::RwLock<Vec<async_channel::Sender<Self::ReturnType>>> {
            static SENDERS: std::sync::RwLock<
                Vec<async_channel::Sender<<$self_t as SystemModule>::ReturnType>>,
            > = std::sync::RwLock::new(vec![]);
            &SENDERS
        }
    };
}

pub trait SystemModule {
    type ReturnType;

    fn senders() -> &'static RwLock<Vec<Sender<Self::ReturnType>>>;
    fn get() -> Option<Self::ReturnType>;
    fn set(_: Self::ReturnType);
    fn listen();
    fn rx() -> Receiver<Self::ReturnType>
    where
        <Self as SystemModule>::ReturnType: 'static,
    {
        let (tx, rx) = async_channel::unbounded();
        Self::senders().write().unwrap().push(tx);
        rx
    }
    // Async variants of get/set (optional)
    async fn get_async() -> Option<Self::ReturnType> {
        Self::get()
    }
    async fn set_async(_: Self::ReturnType) {}
}

// more or less https://gtk-rs.org/gtk4-rs/git/book/main_event_loop.html
pub fn runtime() -> &'static Runtime {
    static RUNTIME: OnceLock<Runtime> = OnceLock::new();
    RUNTIME.get_or_init(|| {
        Runtime::new().expect("Setting up tokio runtime for system listeners failed.")
    })
}
