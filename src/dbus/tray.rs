use async_bus::{Bus, Receiver};
use system_tray::{client::Client, item::StatusNotifierItem, menu::TrayMenu};

use crate::dbus::runtime;
use lazy_static::lazy_static;

lazy_static! {
    static ref BUS: Bus<Event> = Bus::new(128);
}

type StatusItem = (StatusNotifierItem, Option<TrayMenu>);

#[derive(Clone, Debug)]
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

        let mut prev_items = client.items().lock().unwrap().clone();
        while let Ok(ev) = tray_rx.recv().await {
            let items = client.items().lock().unwrap().clone();
            match ev {
                system_tray::client::Event::Update(address, _) => {
                    let item = items.get(&address).unwrap().clone();
                    BUS.queue(Event::Update(item)).await;
                }
                system_tray::client::Event::Add(address, _) => {
                    let item = items.get(&address).unwrap().clone();
                    BUS.queue(Event::Add(item)).await;
                }
                system_tray::client::Event::Remove(address) => {
                    let id = prev_items.get(&address).unwrap().0.id.clone();
                    BUS.queue(Event::Remove(id)).await;
                }
            }
            prev_items = items;
        }
    });
}

pub fn rx() -> Receiver<Event> {
    BUS.new_rx()
}
