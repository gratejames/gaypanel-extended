use std::{collections::HashMap, fmt::Debug, sync::Arc};

use system_tray::{
    client::{ActivateRequest, Client, UpdateEvent},
    item::StatusNotifierItem,
    menu::TrayMenu,
};
use tokio::sync::Mutex;

use crate::{
    core::{ActionsReceiver, Bus},
    module, warn,
};

// Cache
static CACHE: LazyLock<Mutex<Vec<StatusItem>>> = LazyLock::new(|| Mutex::new(vec![]));
// Stores some global information that should really just be in menu/item structs. Bwah
pub static ADDRESS_TABLE: LazyLock<Mutex<HashMap<String, String>>> =
    LazyLock::new(|| Mutex::new(HashMap::default()));
pub static MENU_TABLE: LazyLock<Mutex<HashMap<String, String>>> =
    LazyLock::new(|| Mutex::new(HashMap::default()));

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

pub type State = Vec<Event>;
pub struct Tray;

module!(Tray {
    event: Event,
    action: Action,
    state: State
});

impl Tray {
    async fn _init(bus: &Bus<Event>, arx: ActionsReceiver<Action>) {
        let client = Arc::new(Client::new().await.unwrap());

        {
            let client = client.clone();
            tokio::spawn(async move {
                while let Ok(ev) = arx.recv().await {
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
                            MENU_TABLE.lock().await.insert(item.0.id.clone(), path);
                        }
                        _ => {
                            let _ = bus.send(Event::Update(item));
                        }
                    }
                }
                system_tray::client::Event::Add(address, _) => {
                    let item = items.get(&address).unwrap().clone();
                    ADDRESS_TABLE
                        .lock()
                        .await
                        .insert(item.0.id.clone(), address);
                    CACHE.lock().await.push(item.clone()); // Add to cache
                    let _ = bus.send(Event::Add(item));
                }
                system_tray::client::Event::Remove(address) => {
                    if let Some(item) = prev_items.get(&address)
                        && let id = item.0.id.clone()
                    {
                        // Remove from cache
                        if let mut cache = CACHE.lock().await
                            && let Some(position) = cache.iter().position(|item| item.0.id == id)
                        {
                            cache.remove(position);
                        }
                        // Queue event
                        let _ = bus.send(Event::Remove(id));
                    } else {
                        warn!("Attempt to remove a nonexistent tray item!");
                    }
                }
            }
            prev_items = items;
        }
    }

    async fn _state() -> Vec<Event> {
        CACHE
            .lock()
            .await
            .iter()
            .map(|item| Event::Add(item.clone()))
            .collect()
    }

    pub async fn lookup_address(id: &String) -> Option<String> {
        let addresses = ADDRESS_TABLE.lock().await;
        addresses.get(id).cloned()
    }

    pub async fn lookup_menu_path(id: &String) -> Option<String> {
        let paths = MENU_TABLE.lock().await;
        paths.get(id).cloned()
    }
}
