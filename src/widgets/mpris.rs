use crate::setup_popover;
use adw::prelude::*;
use adw::subclass::prelude::*;
use glib::Properties;
use gtk::glib;
use gtk::{CompositeTemplate, gio};
use std::cell::RefCell;

mod imp {
    use std::sync::{
        Arc, RwLock,
        atomic::{AtomicBool, Ordering},
    };

    use gtk::{gdk_pixbuf, glib::clone};
    use mpris::{Event, Metadata, PlaybackStatus, Player, PlayerFinder};
    use tokio::runtime::Runtime;

    use crate::{system, widgets::runtime};

    use super::*;

    #[derive(Debug, Default, Properties, CompositeTemplate)]
    #[template(file = "resources/ui/widgets/mpris.blp")]
    #[properties(wrapper_type = super::MprisWidget)]
    pub struct MprisWidget {
        #[property(get, set)]
        pub format: RefCell<String>,
        #[property(get, set)]
        pub current_player: RefCell<String>,
        #[property(get, set)]
        pub popover: RefCell<gtk::Popover>,
        #[template_child]
        pub button: TemplateChild<gtk::Button>,
        #[template_child]
        pub song_title: TemplateChild<gtk::Label>,
        #[template_child]
        pub status: TemplateChild<gtk::Image>,
        #[template_child]
        pub cover: TemplateChild<gtk::Image>,
    }

    impl MprisWidget {
        fn update_metadata(&self, metadata: &Metadata) {
            let format = self
                .format
                .borrow()
                .replace("{title}", metadata.title().unwrap_or_default())
                .replace("{artist}", &metadata.artists().unwrap_or_default().join(""));
            self.song_title.set_label(&format);
            // URI might be a file or external uri. Use reqwest to pull it
            // TODO this must be async
            if let Some(uri) = metadata.art_url() {
                let uri = uri.to_string();
                let (tx, rx) = async_channel::bounded(1);
                runtime().spawn(async move {
                    if let Ok(rq) = reqwest::get(uri).await
                        && let Ok(image_bytes) = rq.bytes().await
                    {
                        tx.send(Some(image_bytes)).await.unwrap();
                    } else {
                        tx.send(None).await.unwrap();
                    }
                });
                glib::spawn_future_local(clone!(
                    #[strong(rename_to=cover)]
                    self.cover,
                    async move {
                        if let Ok(Some(image_bytes)) = rx.recv().await {
                            let image_stream = gio::MemoryInputStream::from_bytes(
                                &glib::Bytes::from(&image_bytes),
                            );
                            let image_pixbuf = gdk_pixbuf::Pixbuf::from_stream(
                                &image_stream,
                                Some(&gio::Cancellable::new()),
                            )
                            .unwrap();
                            cover.set_visible(true);
                            cover.set_from_pixbuf(Some(&image_pixbuf));
                        } else {
                            cover.set_visible(false);
                        }
                    }
                ));
            } else {
                self.cover.set_visible(false);
            }
        }

        fn update_status(&self, status: PlaybackStatus) {
            if status == PlaybackStatus::Stopped {
                self.obj().set_visible(false);
            }
            self.status.set_icon_name(Some(match status {
                PlaybackStatus::Paused => "media-playback-pause-symbolic",
                PlaybackStatus::Playing => "media-playback-start-symbolic",
                PlaybackStatus::Stopped => "media-playback-stop-symbolic",
            }));
            self.button.remove_css_class("paused");
            self.button.remove_css_class("playing");
            self.button.remove_css_class("stopped");
            self.button.add_css_class(match status {
                PlaybackStatus::Paused => "paused",
                PlaybackStatus::Playing => "playing",
                PlaybackStatus::Stopped => "stopped",
            });
        }

        fn update_init(&self) {
            if let Ok(player) = PlayerFinder::new()
                .expect("Could not connect to D-Bus")
                .find_active()
            {
                self.obj().set_visible(true);
                self.update_metadata(&player.get_metadata().unwrap());
                self.update_status(player.get_playback_status().unwrap());
            } else {
                self.obj().set_visible(false);
            }
        }

        fn init_listener(&self) {
            let this = self.downgrade();
            let (tx, rx) = async_channel::unbounded();
            let (tx_player, rx_player) = async_channel::unbounded();
            // Listener for MPRIS events
            std::thread::spawn(move || {
                loop {
                    let finder =
                        PlayerFinder::new().expect("MprisWidget: Could not connect to D-Bus");
                    if let Ok(player) = finder.find_active() {
                        // FIXME if find_active isn't blocking this loop sure is heavy on performance
                        // Initial update
                        if let Ok(metadata) = player.get_metadata()
                            && player.get_playback_status().unwrap() != PlaybackStatus::Stopped
                        {
                            tx.send_blocking(Some(Event::TrackChanged(metadata)))
                                .unwrap();
                            tx.send_blocking(Some(Event::Playing)).unwrap();
                        }
                        tx_player
                            .send_blocking(player.identity().to_string())
                            .unwrap();
                        // Listen for events
                        let running = Arc::new(AtomicBool::new(true));
                        let listen_thread = std::thread::spawn(clone!(
                            #[strong]
                            tx,
                            #[strong]
                            running,
                            move || {
                                let player = PlayerFinder::new().unwrap().find_active().unwrap();
                                let mut events = player.events().unwrap();
                                while let Some(Ok(event)) = events.next()
                                    && running.load(Ordering::Relaxed)
                                {
                                    tx.send_blocking(Some(event)).unwrap();
                                }
                                tx.send_blocking(None).unwrap();
                            }
                        ));
                        while let Ok(active) = finder.find_active()
                            && (active.bus_name() == player.bus_name()
                                || active.get_playback_status().unwrap() != PlaybackStatus::Playing)
                            && !listen_thread.is_finished()
                        {}
                        running.store(false, Ordering::Relaxed); // Kill thread
                    }
                }
            });
            // Updates the widget
            glib::spawn_future_local(async move {
                while let Ok(event) = rx.recv().await {
                    if let Some(this) = this.upgrade() {
                        this.obj().set_visible(event.is_some());
                        match event {
                            Some(Event::TrackChanged(metadata)) => this.update_metadata(&metadata),
                            Some(Event::Paused) => this.update_status(PlaybackStatus::Paused),
                            Some(Event::Playing) => this.update_status(PlaybackStatus::Playing),
                            Some(Event::Stopped) => this.obj().set_visible(false),
                            Some(Event::PlayerShutDown) => this.obj().set_visible(false),
                            _ => (),
                        }
                    }
                }
            });
            // Updates the current player
            let this = self.downgrade();
            glib::spawn_future_local(async move {
                while let Ok(event) = rx_player.recv().await {
                    if let Some(this) = this.upgrade() {
                        this.obj().set_property("current_player", event);
                    }
                }
            });
        }
    }

    #[glib::object_subclass]
    impl ObjectSubclass for MprisWidget {
        const NAME: &'static str = "MprisWidget";
        type Type = super::MprisWidget;
        type ParentType = gtk::Box;

        fn class_init(klass: &mut Self::Class) {
            Self::bind_template(klass);
        }

        fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
            obj.init_template();
        }
    }

    #[glib::derived_properties]
    impl ObjectImpl for MprisWidget {
        fn constructed(&self) {
            let this = self.downgrade();
            self.init_listener();
            self.button.connect_clicked(move |_| {
                let current_player = this.upgrade().unwrap().current_player.borrow().clone();
                let finder = PlayerFinder::new().unwrap();
                if let Ok(player) = finder.find_by_name(&current_player) {
                    player.play_pause().unwrap();
                } else if let Ok(player) = finder.find_active() {
                    player.play_pause().unwrap();
                }
            });
            // TODO maybe make a popover on right click?
            //setup_popover!(self);
        }

        fn dispatch_properties_changed(&self, p: &[glib::ParamSpec]) {
            for s in p {
                if s.name() == "format" {
                    self.update_init();
                }
            }
        }
    }
    impl WidgetImpl for MprisWidget {}
    impl BoxImpl for MprisWidget {}
}

glib::wrapper! {
    pub struct MprisWidget(ObjectSubclass<imp::MprisWidget>)
        @extends gtk::Box, gtk::Widget,
        @implements  gtk::ConstraintTarget, gtk::Accessible, gtk::Buildable;
}
