use futures::StreamExt;
use nmrs::{NetworkEvent, NetworkManager, NetworkSnapshot};
use tokio::sync::Mutex;

use crate::{
    core::{ActionsReceiver, Bus},
    error, module, warn,
};

pub mod types;

use types::{Device, DeviceState, Network};

static STATE: LazyLock<Mutex<Option<NetworkSnapshot>>> = LazyLock::new(|| Mutex::new(None));

#[derive(Clone, Debug)]
pub enum Event {
    Devices(Vec<Device>),
    Networks(Vec<Network>),
    /// Returns the state of (all) radio devices. They
    /// may be enabled or disabled, or nonexistent, in
    /// which case you would receive Event::Radio(none).
    Radio(Option<bool>),
    Unhandled,
}

#[derive(Clone, Debug)]
pub enum Action {
    Scan,
    /// Sets (all) radio devices to be enabled/disabled
    Radio(bool),
}

pub struct Networks;

module!(Networks {
    event: Event,
    action: Action
});

/// NetworkManager impls for Networks
mod networkmanager;
