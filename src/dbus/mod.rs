use std::sync::OnceLock;

use tokio::runtime::Runtime;

pub mod tray;

// more or less https://gtk-rs.org/gtk4-rs/git/book/main_event_loop.html
pub fn runtime() -> &'static Runtime {
    static RUNTIME: OnceLock<Runtime> = OnceLock::new();
    RUNTIME.get_or_init(|| {
        Runtime::new().expect("Setting up tokio runtime for system listeners failed.")
    })
}
