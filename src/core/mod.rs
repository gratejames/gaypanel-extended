pub mod dbus;
pub mod system;
pub mod wayland;

use std::sync::{Arc, LazyLock};

use tokio::{runtime::Runtime, sync::broadcast::Receiver};

pub static RUNTIME: LazyLock<Runtime> = LazyLock::new(|| Runtime::new().unwrap());

pub type Bus<T> = Arc<tokio::sync::broadcast::Sender<T>>;
pub type ActionsReceiver<T> = async_channel::Receiver<T>;

pub trait Module {
    type Event: Clone;
    type Action: Clone;
    type State: Clone;

    /// Initializes the module by starting its inner event loop; assumes it is running inside a Tokio runtime.
    /// Clients can connect to the module by getting a receiver for events (`Module::rx`) or sending an action,
    /// through `Module::act`.
    async fn init();

    /// Sends an action to the event loop(s) created in `Module::init`.
    async fn act(_: Self::Action);

    /// Creates a new listener for events.
    fn rx() -> Receiver<Self::Event>;

    /// Gets the current state of the module.
    async fn state() -> Self::State;
}

#[macro_export]
macro_rules! module {
    ($m:ident { event: $e:ident, action: $a:ident, state: $s:ident }) => {
        use std::sync::{Arc, LazyLock};
        use tokio::sync::broadcast::{self};

        use $crate::core::Module;

        // Create a BUS for Event types
        static BUS: LazyLock<Arc<broadcast::Sender<$e>>> = LazyLock::new(|| {
            let (tx, rx) = broadcast::channel(32);
            drop(rx);
            Arc::new(tx)
        });

        // Create a single mpsc channel for Action types
        static ACTIONS: LazyLock<(async_channel::Sender<$a>, async_channel::Receiver<$a>)> =
            LazyLock::new(|| async_channel::unbounded::<$a>());

        impl Module for $m {
            type Event = $e;
            type Action = $a;
            type State = $s;

            /// Must be provided by the module: _init and _state

            async fn init() {
                Self::_init(&BUS, ACTIONS.1.clone()).await;
            }

            async fn state() -> Self::State {
                Self::_state().await
            }

            /// Automatically generated

            async fn act(action: Self::Action) {
                let _ = ACTIONS.0.send(action).await;
            }

            fn rx() -> broadcast::Receiver<Self::Event> {
                BUS.subscribe()
            }
        }
    };
}
