use std::{
    path::PathBuf,
    sync::{Arc, RwLock},
};

use adw::prelude::*;
use gtk::Application;
use gtk::{
    gdk::{Display, Monitor},
    gio::ListModel,
    glib::clone,
};
use gtk4_layer_shell::LayerShell;
use regex::Regex;

use crate::widgets::window::GayPanel;

type CursedVec = Arc<RwLock<Vec<String>>>;
pub struct PanelServer {
    // we have to keep our own list of monitor names so get ready cause this is gonna be CURSED
    monitor_names: CursedVec,
    monitors: ListModel,
    panels: Vec<(String, PathBuf)>, // hash map for depressed losers
}

impl PanelServer {
    /// Creates a new PanelServer by getting the default display's list of monitors
    pub fn new() -> Self {
        let mons = Display::default().unwrap().monitors();
        let panels = if let Ok(dir) =
            std::fs::read_dir(std::env::var("HOME").unwrap() + "/.config/gaypanel/bars")
        {
            dir.filter_map(|entry| {
                // Basically check to see if it's valid and a file
                if let Ok(entry) = entry
                    && let Ok(file_type) = entry.file_type()
                    && file_type.is_file()
                {
                    let regex = Regex::new(" *monitor: \"(.*)\";.*").unwrap();
                    let monitor = if let Some(r_match) =
                        regex.captures(&std::fs::read_to_string(entry.path()).unwrap())
                    {
                        r_match.get(1).unwrap().as_str().to_string()
                    } else {
                        "primary".to_string()
                    };
                    Some((monitor, entry.path()))
                } else {
                    None
                }
            })
            .collect()
        } else {
            println!(
                "WARNING: gaypanel couldn't find a config directory.
                Create ~/.config/gaypanel/bars and store bar configurations as .blp files for your own custom bar."
            );
            vec![]
        };
        PanelServer {
            monitor_names: Arc::new(RwLock::new(
                mons.iter::<Monitor>()
                    .map(|m| m.unwrap().connector().unwrap().to_string())
                    .collect::<Vec<String>>(),
            )),
            monitors: mons,
            panels,
        }
    }

    pub fn create_init(&self, application: &Application) {
        PanelServer::create_necessary(
            application,
            self.monitors
                .iter::<Monitor>()
                .filter_map(|x| if let Ok(x) = x { Some(x) } else { None })
                .zip(self.monitor_names.read().unwrap().iter().map(|x| x.clone()))
                .collect::<Vec<(Monitor, String)>>(),
            &self.panels,
        );
    }

    /// Listen for monitor changes (and act accordingly)
    pub fn listen(&self, application: &Application) {
        self.monitors.connect_items_changed(clone!(
            #[strong]
            application,
            #[strong(rename_to=panels)]
            self.panels,
            #[strong(rename_to=monitor_names)]
            self.monitor_names,
            move |mons, position, removed, added| {
                if removed > 0 {
                    let _mon = monitor_names.write().unwrap().remove(position as usize);
                    PanelServer::destroy_all(&application);
                    PanelServer::create_necessary(
                        &application,
                        mons.iter::<Monitor>()
                            .filter_map(|x| if let Ok(x) = x { Some(x) } else { None })
                            .zip(monitor_names.read().unwrap().iter().map(|x| x.clone()))
                            .collect::<Vec<(Monitor, String)>>(),
                        &panels,
                    );
                }
                if added == 1 {
                    let mon = mons
                        .iter::<Monitor>()
                        .nth(position as usize)
                        .unwrap()
                        .unwrap();
                    let monitor_names = monitor_names.clone();
                    mon.connect_connector_notify(clone!(
                        #[strong]
                        application,
                        #[strong]
                        mons,
                        #[strong]
                        panels,
                        move |mon| {
                            let new = mon.connector().unwrap_or_default().to_string();
                            monitor_names.write().unwrap().push(new.clone());
                            PanelServer::destroy_all(&application);
                            PanelServer::create_necessary(
                                &application,
                                mons.iter::<Monitor>()
                                    .filter_map(|x| if let Ok(x) = x { Some(x) } else { None })
                                    .zip(monitor_names.read().unwrap().iter().map(|x| x.clone()))
                                    .collect::<Vec<(Monitor, String)>>(),
                                &panels,
                            );
                        }
                    ));
                }
            }
        ));
    }

    /// Closes all windows.
    pub fn destroy_all(application: &Application) {
        application.windows().iter().for_each(|w| {
            w.close();
        });
    }

    /// Creates windows that are only for available monitors
    pub fn create_necessary(
        application: &Application,
        monitors: Vec<(Monitor, String)>,
        panels: &Vec<(String, PathBuf)>,
    ) {
        println!("create_necessary called");
        monitors.iter().for_each(move |m| {
            panels.iter().for_each(|p| {
                if p.0 == "all" || p.0 == m.1 {
                    let window = GayPanel::from_builder(application, p.1.clone());
                    window
                        .dynamic_cast_ref::<adw::ApplicationWindow>()
                        .unwrap()
                        .set_monitor(Some(&m.0.clone()));
                    window.set_property("monitor", m.1.clone());
                    window.present();
                }
            });
        });
        // Open monitor: "primary" panels. GTK4/Wayland doesn't have a concept of primary monitors apparently,
        // so we're just making a single panel not assigned to any window.
        panels.iter().for_each(|p| {
            if p.0 == "primary" {
                let window = GayPanel::from_builder(application, p.1.clone());
                window.present();
            }
        });
        // Only on empty `panels`
        if panels.len() == 0 {
            let window = GayPanel::new(application);
            window.present();
        }
    }
}
