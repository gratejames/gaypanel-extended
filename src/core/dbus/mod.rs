use crate::core::{Module, RUNTIME};

mod mpris;
mod tray;

pub use mpris::Mpris;
pub use tray::Tray;

pub fn init() {
    RUNTIME.spawn(async {
        Mpris::init().await;
    });
    RUNTIME.spawn(async {
        Tray::init().await;
    });
}
