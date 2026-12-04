use futures::StreamExt;
use nmrs::{NetworkEvent, NetworkManager, NetworkSnapshot};
use tokio::sync::Mutex;

use crate::{
    core::{ActionsReceiver, Bus},
    error, module, warn,
};

pub mod types;

pub use types::Action;
pub use types::Event;
pub use types::State;
use types::{Device, DeviceState, Network};

static STATE: LazyLock<Mutex<Option<NetworkSnapshot>>> = LazyLock::new(|| Mutex::new(None));

pub struct Networks;

module!(Networks {
    event: Event,
    action: Action,
    state: State
});

/// NetworkManager impls for Networks
mod networkmanager;
