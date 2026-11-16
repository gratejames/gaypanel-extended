use super::*;
use crate::{args, ui::dialog::impls::launcher::Launcher, ui::panel::server::PanelServer};

use inotify::WatchMask;

/// Creates a new adw::Application and connects UI-related events to it.
pub(crate) fn new(args: crate::args::GaypanelArgs) -> adw::Application {
    let application = adw::Application::new(Some(&args.app_id), Default::default());
    application.connect_startup(clone!(
        #[strong]
        args,
        move |_| {
            let mgr = adw::StyleManager::default();

            // Load default css
            css_provider().load_from_string(include_str!("../../resources/ui/styles/style.css"));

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
        // Starts a PanelServer
        let server = PanelServer::new(args.clone().config);
        server.create_init(app);
        server.listen(app);

        // Creates a dummy window
        // PLEASE don't ask me why we need this now (see issues/12)
        let dummy = adw::ApplicationWindow::new(app);
        dummy.set_title(Some("dummy"));

        // Set custom data for global widgets
        unsafe {
            app.set_data("launcher", Launcher::new(app));
        }
    });
    application.add_action_entries(actions::all_app());
    application
}
