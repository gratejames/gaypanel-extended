use adw::prelude::*;
use gtk::{CssProvider, gdk::Display};
use gtk4_layer_shell::{Edge, Layer, LayerShell};

mod system;
mod widgets;

fn activate(application: &gtk::Application) {
    let s = adw::StyleManager::default(); // Simply CREATING this polls the accent color what the FUCK
    s.set_color_scheme(adw::ColorScheme::ForceDark); // TODO make this configurable ig. this makes stuff like icons the right color

    // Creates panel window
    let window = widgets::window::GayPanel::new(application);
    window.init_layer_shell();
    window.set_layer(Layer::Top);
    window.auto_exclusive_zone_enable();

    // Set anchors
    let anchors = [
        (Edge::Left, true),
        (Edge::Right, true),
        (Edge::Top, true),
        (Edge::Bottom, false),
    ];
    for (anchor, state) in anchors {
        window.set_anchor(anchor, state);
    }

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
