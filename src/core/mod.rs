pub mod dbus;
pub mod system;
pub mod wayland;

use std::sync::LazyLock;

use tokio::{runtime::Runtime, sync::broadcast::Receiver};

pub static RUNTIME: LazyLock<Runtime> = LazyLock::new(|| Runtime::new().unwrap());

pub trait Module {
    type Event: Clone;
    type Action: Clone;

    /// Initializes the module by starting its inner event loop; assumes it is running inside a Tokio runtime.
    /// Clients can connect to the module by getting a receiver for events (`Module::rx`) or sending an action,
    /// through `Module::act`.
    async fn init();

    /// Sends an action to the event loop(s) created in `Module::init`.
    async fn act(_: Self::Action);

    /// Creates a new listener for events.
    async fn rx() -> Receiver<Self::Event>;

    /// Gets the current state of the module through a vector of events.
    async fn state() -> Vec<Self::Event>;
}

#[macro_export]
macro_rules! module {
    ($m:ident { event: $e:ident, action: $a:ident }) => {{
        use tokio::sync::{
            Mutex,
            broadcast::{self},
        };

        // pub struct $m {}

        // Create a BUS for Event types
        static BUS: LazyLock<broadcast::Sender<$e>> = LazyLock::new(|| {
            let (tx, rx) = broadcast::channel(32);
            drop(rx);
            tx
        });

        // Create a single mpsc channel for Action types
        static ACTIONS: LazyLock<(async_channel::Sender<$a>, async_channel::Receiver<$a>)> =
            LazyLock::new(|| async_channel::unbounded::<$a>());

        impl Module for $m {
            type Event = $e;
            type Action = $a;

            /// Must be provided by the module: _init and _state

            async fn init() {
                Self::_init(BUS, ACTIONS.1).await;
            }

            pub async fn state() -> Vec<Self::Event> {
                Self::_state().await
            }

            /// Automatically generated

            async fn act(action: Self::Action) {
                ACTIONS.1.send(action).await;
            }

            pub fn rx() -> broadcast::Receiver {
                BUS.subscribe()
            }
        }
    }};
}
