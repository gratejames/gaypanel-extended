use std::{
    fs,
    sync::{Arc, RwLock},
};

use adw::prelude::*;
use gtk::{CssProvider, gdk::Display, glib::clone};
use gtk4_layer_shell::LayerShell;

mod system;
mod widgets;

fn activate(application: &gtk::Application) {
    let s = adw::StyleManager::default();
    s.set_color_scheme(adw::ColorScheme::ForceDark); // TODO make this configurable ig. this makes stuff like icons the right color

    // Creates panel windows on fixed displays
    if let Ok(dir) = std::fs::read_dir(std::env::var("HOME").unwrap() + "/.config/gaypanel/bars") {
        for entry in dir {
            let path = entry.unwrap().path();
            if !fs::read_to_string(path.clone())
                .unwrap()
                .contains("monitor: \"all\"")
            {
                let window = widgets::window::GayPanel::from_builder(application, path);
                let window_mon = window.property::<String>("monitor");
                window.present();
                if window_mon != "primary" {
                    window.set_visible(false);
                }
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
    let monitor_names = Arc::new(RwLock::new(
        mons.iter::<gtk::gdk::Monitor>()
            .map(|m| m.unwrap().connector().unwrap().to_string())
            .collect::<Vec<String>>(),
    ));
    // Creates panel windows with the "all" keyword
    let global_panels = Arc::new(
        if let Ok(dir) =
            std::fs::read_dir(std::env::var("HOME").unwrap() + "/.config/gaypanel/bars")
        {
            let mut paths = vec![];
            dir.for_each(|entry| {
                let path = entry.unwrap().path();
                if fs::read_to_string(path.clone())
                    .unwrap()
                    .contains("monitor: \"all\"")
                {
                    {
                        let path = path.clone();
                        mons.iter::<gtk::gdk::Monitor>().for_each(move |m| {
                            let window =
                                widgets::window::GayPanel::from_builder(application, path.clone());
                            let m = m.unwrap();
                            window
                                .dynamic_cast_ref::<adw::ApplicationWindow>()
                                .unwrap()
                                .set_monitor(Some(&m.clone()));
                            window.set_property(
                                "monitor",
                                format!("all_{}", m.connector().unwrap().to_string()),
                            );
                            window.present();
                        });
                    }
                    paths.push(path);
                }
            });
            paths
        } else {
            vec![]
        },
    );
    // Show windows on fixed displays if that display exists
    mons.iter::<gtk::gdk::Monitor>().for_each(|m| {
        let m = m.unwrap();
        let name = m.connector().unwrap().to_string();
        set_window_mon(&application, &name, Some(&m));
    });
    // Listen for monitor changes and show/hide fixed monitor bars, or create/destroy bars with the "all" keyword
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
                let global_panels = global_panels.clone();
                mon.connect_connector_notify(clone!(
                    #[strong]
                    application,
                    move |mon| {
                        let new = mon.connector().unwrap_or_default().to_string();
                        monitor_names.write().unwrap().push(new.clone());
                        set_window_mon(&application, &new, Some(mon));
                        global_panels.clone().iter().for_each(|p| {
                            let window =
                                widgets::window::GayPanel::from_builder(&application, p.clone());
                            window
                                .dynamic_cast_ref::<adw::ApplicationWindow>()
                                .unwrap()
                                .set_monitor(Some(mon));
                            window.set_property("monitor", format!("all_{}", new));
                            window.present();
                        });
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
        if mon.is_none() && window.property::<String>("monitor") == format!("all_{}", name) {
            window.close();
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
