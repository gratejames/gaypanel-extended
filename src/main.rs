use adw::prelude::*;
use arg::Args;
use gtk::{CssProvider, gdk::Display};
use inotify::WatchMask;

use crate::{panel_server::PanelServer, system::SystemModule};

mod args;
mod panel_server;
mod system;
mod wayland;
mod widgets;

fn activate(application: &gtk::Application) {
    // Start listeners
    system::ppd::PpdModule::listen();
    system::battery::BatteryModule::listen();
    system::bluetooth::BluetoothModule::listen();
    system::network::NetworkModule::listen();
    system::brightness::BrightnessModule::listen();
    system::sound::VolumeModule::listen();

    let server = PanelServer::new();
    server.create_init(application);
    server.listen(application);

    // PLEASE don't ask me why we need this now (see issues/12)
    let dummy = gtk::ApplicationWindow::new(application);
    dummy.set_title(Some("dummy"));
}

fn css_provider() -> CssProvider {
    let provider = CssProvider::new();
    gtk::style_context_add_provider_for_display(
        &Display::default().expect("Could not connect to a display."),
        &provider,
        gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
    );
    provider
}

fn main() {
    let env_args = std::env::args().skip(1).collect::<Vec<String>>();
    let application = gtk::Application::new(Some("ca.potatoe.Gaypanel"), Default::default());
    application.connect_startup(move |app| {
        // Load default css
        css_provider().load_from_string(include_str!("../resources/ui/styles/style.css"));

        // Parse arguments
        println!("args: '{}'", env_args.join(" "));
        match args::GaypanelArgs::from_args(env_args.iter().map(|s| s.as_str())) {
            Ok(parsed) => {
                match parsed.scheme {
                    args::ColorScheme::Light => Some(adw::ColorScheme::ForceLight),
                    args::ColorScheme::Dark => Some(adw::ColorScheme::ForceDark),
                    _ => None,
                }
                .map(|s| adw::StyleManager::default().set_color_scheme(s));
            }
            // Help screen
            Err(arg::ParseKind::Top(arg::ParseError::HelpRequested(e))) => {
                println!("{e}");
                app.quit();
            }
            // Errors
            Err(err) => println!("err={:?}", err),
        }

        // Load/hot reload custom css if it exists
        let custom_provider = css_provider();
        let config_dir = std::env::var("HOME").unwrap() + "/.config/gaypanel/";
        let style_dir = config_dir.clone() + "style.css";

        // Initial load
        if let Ok(style) = std::fs::read_to_string(&style_dir) {
            custom_provider.load_from_string(&style);
        }

        // Set up inotify for hot reload
        let (tx, rx) = async_channel::unbounded::<()>();
        let mut inotify = inotify::Inotify::init().expect("cannot set up inotify");
        if let Ok(_watch) = inotify
            .watches()
            .add(config_dir, WatchMask::MODIFY | WatchMask::CREATE)
        {
            std::thread::spawn(move || {
                loop {
                    let mut buffer = [0; 4096];
                    let events = inotify
                        .read_events_blocking(&mut buffer)
                        .expect("Error while reading events");
                    for _ in events {
                        tx.send_blocking(()).unwrap()
                    }
                }
            });
        }
        // Set up main thread listener
        gtk::glib::spawn_future_local(async move {
            while let Ok(_) = rx.recv().await {
                if let Ok(style) = std::fs::read_to_string(&style_dir) {
                    custom_provider.load_from_string(&style);
                }
            }
        });
    });
    application.connect_activate(|app| {
        activate(app);
    });
    application.run_with_args(&[""]);
}
