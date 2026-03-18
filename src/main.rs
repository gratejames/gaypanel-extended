use adw::prelude::*;
use gtk::{CssProvider, gdk::Display};

mod system;
mod widgets;

fn activate(application: &gtk::Application) {
    let s = adw::StyleManager::default(); // Simply CREATING this polls the accent color what the FUCK
    s.set_color_scheme(adw::ColorScheme::ForceDark); // TODO make this configurable ig. this makes stuff like icons the right color

    // Creates panel window
    let window = widgets::window::GayPanel::new(application, widgets::window::Direction::Top);
    window.present();
}

fn load_css() {
    let provider = CssProvider::new();
    provider.load_from_string(include_str!("../resources/style.css"));
    gtk::style_context_add_provider_for_display(
        &Display::default().expect("Could not connect to a display."),
        &provider,
        gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
    );
}

fn main() {
    let application = gtk::Application::new(Some("ca.potatoe.Gaypanel"), Default::default());
    application.connect_startup(|_| load_css());
    application.connect_activate(|app| {
        activate(app);
    });
    application.run();
}
