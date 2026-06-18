pub mod error;
pub mod outputs;
pub mod workspaces;

use smithay_client_toolkit::{
    delegate_registry,
    output::OutputState,
    registry::{ProvidesRegistryState, RegistryState},
    registry_handlers,
    workspace_manager::*,
};
use wayland_client::{Connection, globals::registry_queue_init};

#[macro_export]
macro_rules! wayland_senders {
    ($ty: ty) => {
        pub fn senders() -> &'static std::sync::RwLock<Vec<async_channel::Sender<$ty>>> {
            static SENDERS: std::sync::RwLock<Vec<async_channel::Sender<$ty>>> =
                std::sync::RwLock::new(vec![]);
            &SENDERS
        }
        pub fn rx() -> async_channel::Receiver<$ty> {
            let (tx, rx) = async_channel::unbounded();
            senders().write().unwrap().push(tx);
            rx
        }
    };
}

struct State {
    registry_state: RegistryState,
    workspace_manager: WorkspaceManager,
    output_state: OutputState,
}

pub fn init() -> Result<(), error::WaylandError> {
    let connection = Connection::connect_to_env()?;
    let (globals, mut queue) = match registry_queue_init(&connection) {
        Ok(r) => r,
        Err(e) => return Err(e.into()),
    };
    let qh = queue.handle();

    // Create state, initialise backends (e.g. workspaces)
    let mut state = State {
        registry_state: RegistryState::new(&globals),
        workspace_manager: WorkspaceManager::new(&globals, &qh),
        output_state: OutputState::new(&globals, &qh),
    };

    std::thread::spawn(move || {
        loop {
            queue.blocking_dispatch(&mut state).unwrap();
        }
    });
    Ok(())
}

impl ProvidesRegistryState for State {
    fn registry(&mut self) -> &mut RegistryState {
        &mut self.registry_state
    }

    registry_handlers! {}
}

delegate_registry!(State);
smithay_client_toolkit::delegate_dispatch2!(State);
