use adw::prelude::*;
use arg::Args;
use gtk::{CssProvider, gdk::Display, glib::clone};
use inotify::WatchMask;

use crate::{panel_server::PanelServer, system::SystemModule};

mod args;
mod dbus;
mod panel_server;
mod system;
mod wayland;
mod widgets;

#[macro_export]
macro_rules! bus {
    () => {{
        let (tx, mut rx) = async_broadcast::broadcast(128);
        // Put receiver in endless hell so the channel never dies
        tokio::runtime::Runtime::new().unwrap().spawn(async move {
            loop {
                let _ = rx.recv().await;
            }
        });
        // (Customise tx here)
        tx
    }};
}

fn activate(application: &gtk::Application, args: args::GaypanelArgs) {
    // Start listeners
    system::ppd::PpdModule::listen();
    system::battery::BatteryModule::listen();
    system::bluetooth::BluetoothModule::listen();
    system::network::NetworkModule::listen();
    system::brightness::BrightnessModule::listen();
    system::sound::VolumeModule::listen();

    let server = PanelServer::new(args.config);
    server.create_init(application);
    server.listen(application);

    // PLEASE don't ask me why we need this now (see issues/12)
    let dummy = gtk::ApplicationWindow::new(application);
    dummy.set_title(Some("dummy"));
}

fn css_provider() -> CssProvider {
    let provider = CssProvider::new();
    let mgr = adw::StyleManager::default();
    gtk::style_context_add_provider_for_display(
        &Display::default().expect("Could not connect to a display."),
        &provider,
        gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
    );
    mgr.connect_dark_notify(clone!(
        #[strong(rename_to=prov)]
        provider,
        move |mgr| {
            prov.set_prefers_color_scheme(if mgr.is_dark() {
                gtk::InterfaceColorScheme::Dark
            } else {
                gtk::InterfaceColorScheme::Light
            })
        }
    ));
    provider.set_prefers_color_scheme(if mgr.is_dark() {
        gtk::InterfaceColorScheme::Dark
    } else {
        gtk::InterfaceColorScheme::Light
    });
    provider
}

fn main() {
    // Parse argments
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
    // Start application
    let application = gtk::Application::new(Some("ca.potatoe.Gaypanel"), Default::default());
    application.connect_startup(clone!(
        #[strong]
        args,
        move |_| {
            let mgr = adw::StyleManager::default();

            // Load default css
            css_provider().load_from_string(include_str!("../resources/ui/styles/style.css"));

            // Force colorscheme(?)
            if let Some(s) = match args.scheme {
                args::ColorScheme::Light => Some(adw::ColorScheme::ForceLight),
                args::ColorScheme::Dark => Some(adw::ColorScheme::ForceDark),
                args::ColorScheme::System => Some(adw::ColorScheme::Default),
            } {
                mgr.set_color_scheme(s)
            }

            // Load/hot reload custom css if it exists
            let custom_provider = css_provider();
            let style_dir = args.config.clone() + "/style.css";

            // Initial load
            if let Ok(style) = std::fs::read_to_string(&style_dir) {
                custom_provider.load_from_string(&style);
            }

            // Set up inotify for hot reload
            let (tx, rx) = async_channel::unbounded::<()>();
            let mut inotify = inotify::Inotify::init().expect("cannot set up inotify");
            if let Ok(_watch) = inotify
                .watches()
                .add(args.config.clone(), WatchMask::MODIFY | WatchMask::CREATE)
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
                while rx.recv().await.is_ok() {
                    if let Ok(style) = std::fs::read_to_string(&style_dir) {
                        custom_provider.load_from_string(&style);
                    }
                }
            });
        }
    ));
    application.connect_activate(move |app| {
        activate(app, args.clone());
    });
    application.run_with_args(&[""]);
}
