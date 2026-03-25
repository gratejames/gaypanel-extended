use std::sync::RwLock;

use adw::prelude::*;
use gtk::{CssProvider, gdk::Display, glib::clone};
use gtk4_layer_shell::LayerShell;

mod system;
mod widgets;

fn activate(application: &gtk::Application) {
    let s = adw::StyleManager::default();
    s.set_color_scheme(adw::ColorScheme::ForceDark); // TODO make this configurable ig. this makes stuff like icons the right color

    // Creates panel windows
    if let Ok(dir) = std::fs::read_dir(std::env::var("HOME").unwrap() + "/.config/gaypanel/bars") {
        for entry in dir {
            let window =
                widgets::window::GayPanel::from_builder(application, entry.unwrap().path());
            let window_mon = window.property::<String>("monitor");
            window.present();
            if window_mon != "primary" && window_mon != "all" {
                window.set_visible(false);
            }
        }
    } else {
        let window = widgets::window::GayPanel::new(application);
        window.present();
        println!(
            "WARNING: gaypanel couldn't find a config directory.
            Create ~/.config/gaypanel/bars and store bar configurations as .blp files for your own custom bar."
        );
    }

    monitor_monitors(application);
}

fn monitor_monitors(application: &gtk::Application) {
    let mons = Display::default().unwrap().monitors();
    // we have to keep our own list of monitor names so get ready cause this is gonna be CURSED
    let monitor_names = std::sync::Arc::new(RwLock::new(
        mons.iter::<gtk::gdk::Monitor>()
            .map(|m| m.unwrap().connector().unwrap().to_string())
            .collect::<Vec<String>>(),
    ));
    // Show windows
    mons.iter::<gtk::gdk::Monitor>().for_each(|m| {
        let m = m.unwrap();
        let name = m.connector().unwrap().to_string();
        set_window_mon(&application, &name, Some(&m));
    });
    // Listen for monitor changes
    mons.connect_items_changed(clone!(
        #[strong]
        application,
        move |mons, position, removed, added| {
            if removed > 0 {
                let mon = monitor_names.write().unwrap().remove(position as usize);
                set_window_mon(&application, &mon, None);
            }
            if added == 1 {
                let mon = mons
                    .iter::<gtk::gdk::Monitor>()
                    .nth(position as usize)
                    .unwrap()
                    .unwrap();
                let monitor_names = monitor_names.clone();
                mon.connect_connector_notify(clone!(
                    #[strong]
                    application,
                    move |mon| {
                        let new = mon.connector().unwrap_or_default().to_string();
                        monitor_names.write().unwrap().push(new.clone());
                        set_window_mon(&application, &new, Some(mon));
                    }
                ));
            }
        }
    ));
}

/// Hides/shows all windows with a monitor
fn set_window_mon(application: &gtk::Application, name: &str, mon: Option<&gtk::gdk::Monitor>) {
    application.windows().iter().for_each(|window| {
        if window.property::<String>("monitor") == name {
            window.set_visible(mon.is_some());
            window.set_monitor(mon);
        }
    });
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
