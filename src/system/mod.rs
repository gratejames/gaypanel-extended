use std::sync::RwLock;

use async_channel::{Receiver, Sender};

pub mod battery;
pub mod bluetooth;
pub mod brightness;
pub mod network;
pub mod ppd;
pub mod sound;

#[macro_export]
macro_rules! senders {
    ($self_t: ty) => {
        static SENDERS: RwLock<Vec<Sender<<$self_t as SystemModule>::ReturnType>>> =
            RwLock::new(vec![]);
    };
}

pub trait SystemModule {
    type ReturnType;

    fn senders() -> &'static RwLock<Vec<Sender<Self::ReturnType>>>;
    fn get() -> Self::ReturnType;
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
}
