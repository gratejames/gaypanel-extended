use adw::prelude::*;
use arg::Args;

use crate::system::SystemModule;

mod args;
mod dbus;
mod panel_server;
mod system;
mod ui;
mod wayland;

use lazy_static::lazy_static;
use tokio::runtime::Runtime;

lazy_static! {
    pub static ref RUNTIME: Runtime = Runtime::new().unwrap();
}

fn main() {
    // Parse arguments
    let env_args = std::env::args().skip(1).collect::<Vec<String>>();
    let args = match args::GaypanelArgs::from_args(env_args.iter().map(|s| s.as_str())) {
        Ok(parsed) => parsed,
        // Help screen
        Err(arg::ParseKind::Top(arg::ParseError::HelpRequested(e))) => {
            println!("{e}");
            return;
        }
        // Errors
        Err(err) => panic!("err={:?}", err),
    };
    // Create application
    let application = ui::application::new(args);
    // Start listeners
    application.connect_activate(|_| {
        system::ppd::PpdModule::init();
        system::battery::BatteryModule::init();
        system::bluetooth::BluetoothModule::init();
        system::network::NetworkModule::init();
        system::brightness::BrightnessModule::init();
        system::sound::VolumeModule::init();
        dbus::tray::init();
        dbus::mpris::init();
    });
    // Run
    application.run_with_args(&[""]);
}
