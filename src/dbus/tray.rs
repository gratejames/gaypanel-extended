use async_broadcast::{Receiver, Sender};
use system_tray::{client::Client, data::BaseMap, item::StatusNotifierItem, menu::TrayMenu};

use crate::{bus, dbus::runtime};
use lazy_static::lazy_static;

lazy_static! {
    static ref BUS: Sender<Event> = bus!();
}

type StatusItem = (StatusNotifierItem, Option<TrayMenu>);

#[derive(Clone)]
pub enum Event {
    Update(StatusItem),
    Add(StatusItem),
    Remove(String),
}

pub fn run() {
    // FIXME
    // let (action_tx, action_rx) = async_channel::unbounded::<Action>();

    runtime().spawn(async move {
        let client = Client::new().await.unwrap();
        let mut tray_rx = client.subscribe();

        while let Ok(ev) = tray_rx.recv().await {
            let items = client.items().lock().unwrap().clone();
            match ev {
                system_tray::client::Event::Update(address, _) => {
                    let item = items.get(&address).unwrap().clone();
                    BUS.broadcast(Event::Update(item)).await.unwrap();
                }
                system_tray::client::Event::Add(address, _) => {
                    let item = items.get(&address).unwrap().clone();
                    BUS.broadcast(Event::Add(item)).await.unwrap();
                }
                system_tray::client::Event::Remove(address) => {
                    BUS.broadcast(Event::Remove(address)).await.unwrap();
                }
            }
        }
    });
}

pub fn listen() -> Receiver<Event> {
    BUS.new_receiver()
}
