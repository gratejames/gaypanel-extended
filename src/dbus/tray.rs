use std::{collections::HashMap, fmt::Debug, sync::Arc};

use system_tray::{
    client::{ActivateRequest, Client, UpdateEvent},
    item::StatusNotifierItem,
    menu::TrayMenu,
};
use tokio::sync::Mutex;
use tokio::sync::broadcast::{self, Receiver, Sender};

use crate::{RUNTIME, dbus::runtime};
use lazy_static::lazy_static;

lazy_static! {
    static ref BUS: Sender<Event> = {
        let (tx, rx) = broadcast::channel(32);
        drop(rx);
        tx
    };
    static ref ACTIONS: (
        async_channel::Sender<Action>,
        async_channel::Receiver<Action>
    ) = async_channel::unbounded::<Action>();
    // Cache
    static ref CACHE : Mutex<Vec<StatusItem>> = Mutex::new(vec![]);
    // Stores some global information that should really just be in menu/item structs. Bwah
    pub static ref address_table: Mutex<HashMap<String, String>> = Mutex::new(HashMap::default());
    pub static ref menu_path_table: Mutex<HashMap<String, String>> = Mutex::new(HashMap::default());
}

type StatusItem = (StatusNotifierItem, Option<TrayMenu>);

#[derive(Clone, Debug)]
pub enum Event {
    Update(StatusItem),
    Add(StatusItem),
    Remove(String),
}

#[derive(Clone, Debug)]
pub enum Action {
    Activate(ActivateRequest),
}

pub fn init() {
    RUNTIME.spawn(async move {
        let client = Arc::new(Client::new().await.unwrap());

        {
            let client = client.clone();
            tokio::spawn(async move {
                while let Ok(ev) = ACTIONS.1.recv().await {
                    match ev {
                        Action::Activate(req) => client.activate(req).await.unwrap(),
                    }
                }
            });
        }

        // Listen for events and broadcast them
        let mut tray_rx = client.subscribe();
        let mut prev_items = client.items().lock().unwrap().clone();
        while let Ok(ev) = tray_rx.recv().await {
            let items = client.items().lock().unwrap().clone();
            match ev {
                system_tray::client::Event::Update(address, event) => {
                    let item = items.get(&address).unwrap().clone();

                    // If an item in the cache is being updated, replace it
                    if let mut cache = CACHE.lock().await
                        && let Some(position) = cache.iter().position(|i| i.0.id == item.0.id)
                    {
                        cache.remove(position);
                        cache.push(item.clone());
                    }

                    match event {
                        UpdateEvent::MenuConnect(path) => {
                            menu_path_table.lock().await.insert(item.0.id.clone(), path);
                        }
                        _ => {
                            let _ = BUS.send(Event::Update(item));
                        }
                    }
                }
                system_tray::client::Event::Add(address, _) => {
                    let item = items.get(&address).unwrap().clone();
                    address_table
                        .lock()
                        .await
                        .insert(item.0.id.clone(), address);
                    CACHE.lock().await.push(item.clone()); // Add to cache
                    let _ = BUS.send(Event::Add(item));
                }
                system_tray::client::Event::Remove(address) => {
                    let id = prev_items.get(&address).unwrap().0.id.clone();
                    // Remove from cache
                    if let mut cache = CACHE.lock().await
                        && let Some(position) = cache.iter().position(|item| item.0.id == id)
                    {
                        cache.remove(position);
                    }
                    // Queue event
                    let _ = BUS.send(Event::Remove(id));
                }
            }
            prev_items = items;
        }
    });
}

pub fn rx() -> Receiver<Event> {
    BUS.subscribe()
}

pub fn tx() -> async_channel::Sender<Action> {
    ACTIONS.0.clone()
}

pub async fn lookup_address(id: &String) -> Option<String> {
    let addresses = address_table.lock().await;
    addresses.get(id).cloned()
}

pub async fn lookup_menu_path(id: &String) -> Option<String> {
    let paths = menu_path_table.lock().await;
    paths.get(id).cloned()
}

pub async fn cache() -> Vec<Event> {
    CACHE
        .lock()
        .await
        .iter()
        .map(|item| Event::Add(item.clone()))
        .collect()
}
