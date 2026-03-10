use adw::prelude::*;
use gtk::{CssProvider, gdk::Display};
use gtk4_layer_shell::{Edge, Layer, LayerShell};

mod widgets;

fn activate(application: &gtk::Application) {
    // Create a normal GTK window however you like
    //let window = gtk::ApplicationWindow::new(application);
    let window = widgets::window::GayPanel::new(application);

    // Before the window is first realized, set it up to be a layer surface
    window.init_layer_shell();

    // Display above normal windows
    window.set_layer(Layer::Overlay);

    // Push other windows out of the way
    window.auto_exclusive_zone_enable();

    // ... or like this
    // Anchors are if the window is pinned to each edge of the output
    let anchors = [
        (Edge::Left, true),
        (Edge::Right, true),
        (Edge::Top, true),
        (Edge::Bottom, false),
    ];

    for (anchor, state) in anchors {
        window.set_anchor(anchor, state);
    }

    // Set up a widget
    // let label = gtk::Label::new(Some(""));
    // label.set_markup("<span font_desc=\"20.0\">GTK Layer Shell example!</span>");
    // window.set_child(Some(&label));
    window.present();
}

fn load_css() {
    // Load the CSS file and add it to the provider
    let provider = CssProvider::new();
    provider.load_from_string(include_str!("../resources/style.css"));

    // Add the provider to the default screen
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
