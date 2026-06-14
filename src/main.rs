use adw::prelude::*;
use gtk::{CssProvider, gdk::Display};

use crate::{panel_server::PanelServer, system::SystemModule};

mod panel_server;
mod system;
mod wayland;
mod widgets;

fn activate(application: &gtk::Application) {
    let s = adw::StyleManager::default();
    s.set_color_scheme(adw::ColorScheme::ForceDark); // TODO make this configurable ig. this makes stuff like icons the right color

    // Start listeners
    system::ppd::PpdModule::listen();
    system::battery::BatteryModule::listen();
    system::bluetooth::BluetoothModule::listen();
    system::network::NetworkModule::listen();
    system::brightness::BrightnessModule::listen();
    system::sound::VolumeModule::listen();

    // Initialize wayland backend
    wayland::init().unwrap();

    std::thread::spawn(|| {
        let rx = wayland::workspaces::rx();
        while let Ok(event) = rx.recv_blocking() {
            match event {
                wayland::workspaces::Event::Modify(_) => {
                    println!("Workspace was created or destroyed")
                }
                wayland::workspaces::Event::Update(infos) => {
                    infos.iter().for_each(|info| {
                        if let Some(wayland_client::WEnum::Value(state)) = info.state
                            && !state.is_empty()
                        {
                            print!("[{}] ", info.name);
                        } else {
                            print!("{} ", info.name);
                        }
                    });
                    println!();
                }
            }
        }
    });

    let server = PanelServer::new();
    server.create_init(application);
    server.listen(application);

    // PLEASE don't ask me why we need this now (see issues/12)
    let dummy = gtk::ApplicationWindow::new(application);
    dummy.set_title(Some("dummy"));
}

fn load_css(css: &str) {
    let provider = CssProvider::new();
    provider.load_from_string(css);
    gtk::style_context_add_provider_for_display(
        &Display::default().expect("Could not connect to a display."),
        &provider,
        gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
    );
}

fn main() {
    let application = gtk::Application::new(Some("ca.potatoe.Gaypanel"), Default::default());
    application.connect_startup(|_| {
        // Load default css
        load_css(include_str!("../resources/ui/styles/style.css"));
        // Load custom css if it exists
        if let Ok(style) =
            std::fs::read_to_string(std::env::var("HOME").unwrap() + "/.config/gaypanel/style.css")
        {
            load_css(&style);
        }
    });
    application.connect_activate(|app| {
        activate(app);
    });
    application.run();
}
