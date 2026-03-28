use std::{
    fs,
    sync::{Arc, RwLock},
};

use adw::prelude::*;
use gtk::{CssProvider, gdk::Display, glib::clone};
use gtk4_layer_shell::LayerShell;

use crate::panel_server::PanelServer;

mod panel_server;
mod system;
mod widgets;

fn activate(application: &gtk::Application) {
    let s = adw::StyleManager::default();
    s.set_color_scheme(adw::ColorScheme::ForceDark); // TODO make this configurable ig. this makes stuff like icons the right color

    let server = PanelServer::new();
    server.create_init(application);
    server.listen(application);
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
