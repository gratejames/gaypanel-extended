use adw::prelude::*;
use gtk::{CssProvider, gdk::Display};

mod system;
mod widgets;

fn activate(application: &gtk::Application) {
    let s = adw::StyleManager::default(); // Simply CREATING this polls the accent color what the FUCK
    s.set_color_scheme(adw::ColorScheme::ForceDark); // TODO make this configurable ig. this makes stuff like icons the right color

    // Creates panel windows
    if let Ok(dir) = std::fs::read_dir(std::env::var("HOME").unwrap() + "/.config/gaypanel/bars") {
        for entry in dir {
            let window =
                widgets::window::GayPanel::from_builder(application, entry.unwrap().path());
            window.present();
        }
    } else {
        let window = widgets::window::GayPanel::new(application);
        window.present();
        println!(
            "WARNING: gaypanel couldn't find a config directory.
            Create ~/.config/gaypanel/bars and store bar configurations as .blp files for your own custom bar."
        );
    }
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
