use std::{
    cell::RefCell,
    path::{Path, PathBuf},
    sync::{Arc, RwLock, atomic::AtomicBool},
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

#[derive(Default, Clone)]
struct State {
    wayland: Option<Arc<AtomicBool>>,
}

#[derive(Clone)]
pub struct PanelServer {
    // we have to keep our own list of monitor names so get ready cause this is gonna be CURSED
    monitor_names: CursedVec,
    monitors: ListModel,
    panels: Vec<(String, PathBuf)>, // hash map for depressed losers
    state: RefCell<State>,
}

impl PanelServer {
    /// Creates a new PanelServer by getting the default display's list of monitors
    pub fn new(config_dir: String) -> Self {
        let mons = Display::default().unwrap().monitors();
        let panels = if let Ok(dir) = std::fs::read_dir(Path::new(&config_dir).join("bars")) {
            dir.filter_map(|entry| {
                // Basically check to see if it's valid and a file
                if let Ok(entry) = entry
                    && let Ok(file_type) = entry.file_type()
                    && file_type.is_file()
                    && "blp" == entry.path().extension().unwrap_or_default()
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
            state: RefCell::new(State::default()),
        }
    }

    pub fn create_init(&self, application: &Application) {
        PanelServer::init_wayland(&self.state);
        PanelServer::create_necessary(
            application,
            PanelServer::assemble_monitor_list(&self.monitors, &self.monitor_names),
            &self.panels,
        );
    }

    /// Initialise Wayland backend
    fn init_wayland(state: &RefCell<State>) {
        if let Some(state) = state.borrow().wayland.clone() {
            state.store(false, std::sync::atomic::Ordering::Relaxed);
        }
        match crate::wayland::init() {
            Ok(state_wayland) => {
                state.borrow_mut().wayland = Some(state_wayland);
            }
            Err(err) => eprintln!(
                "Wayland backend failed! Does your compositor support the right protocols? Error: {err}"
            ),
        }
    }

    /// Listen for monitor changes (and act accordingly)
    pub fn listen(self, application: &Application) {
        self.monitors.connect_items_changed(clone!(
            #[strong]
            application,
            #[strong(rename_to=panels)]
            self.panels,
            #[strong(rename_to=monitor_names)]
            self.monitor_names,
            #[strong(rename_to=state)]
            self.state,
            move |mons, position, removed, added| {
                PanelServer::init_wayland(&state);
                if removed > 0 {
                    if let Ok(mut names) = monitor_names.write()
                        && !names.is_empty()
                    {
                        names.remove(position as usize);
                    }
                    PanelServer::destroy_all(&application);
                    PanelServer::create_necessary(
                        &application,
                        PanelServer::assemble_monitor_list(mons, &monitor_names),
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
                                PanelServer::assemble_monitor_list(&mons, &monitor_names),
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
            if w.title().is_none() || w.title().unwrap() != "dummy" {
                w.close();
            }
        });
    }

    /// Creates windows that are only for available monitors
    pub fn create_necessary(
        application: &Application,
        monitors: Vec<(String, Monitor)>,
        panels: &[(String, PathBuf)],
    ) {
        // Only on empty `panels`
        if panels.is_empty() {
            let window = GayPanel::new(application);
            window.present();
        } else {
            monitors.iter().for_each(move |m| {
                panels.iter().for_each(|p| {
                    if p.0 == "all" || p.0 == m.0 {
                        let window = GayPanel::from_builder(application, p.1.clone());
                        window
                            .dynamic_cast_ref::<adw::ApplicationWindow>()
                            .unwrap()
                            .set_monitor(Some(&m.1.clone()));
                        window.set_property("monitor", m.0.clone());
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
        }
    }

    /// This function could have been a macro.
    fn assemble_monitor_list(
        monitors: &ListModel,
        monitor_names: &CursedVec,
    ) -> Vec<(String, Monitor)> {
        let monitor_list = monitors.iter::<Monitor>().filter_map(|x| x.ok());
        let monitor_names = monitor_names.read().unwrap().clone();
        let name_list = monitor_names.iter().cloned();
        name_list
            .zip(monitor_list)
            .collect::<Vec<(String, Monitor)>>()
    }
}
