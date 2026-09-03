pub mod error;
pub mod outputs;
pub mod workspaces;

use std::sync::{Arc, atomic::AtomicBool};

use gtk::glib::clone;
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

pub fn init() -> Result<Arc<AtomicBool>, error::WaylandError> {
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

    // Create cancel bool
    let running = Arc::new(AtomicBool::new(true));

    std::thread::spawn(clone!(
        #[strong]
        running,
        move || {
            while running.load(std::sync::atomic::Ordering::Relaxed) {
                queue.blocking_dispatch(&mut state).unwrap();
            }
        }
    ));

    Ok(running)
}

impl ProvidesRegistryState for State {
    fn registry(&mut self) -> &mut RegistryState {
        &mut self.registry_state
    }

    registry_handlers! {}
}

delegate_registry!(State);
smithay_client_toolkit::delegate_dispatch2!(State);
