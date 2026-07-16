use adw::prelude::*;
use adw::subclass::prelude::*;
use glib::Properties;
use gtk::glib;
use gtk::{CompositeTemplate, gio};
use std::cell::RefCell;
pub mod backend;

mod imp {
    use std::sync::{
        Arc, RwLock,
        atomic::{AtomicBool, Ordering},
    };

    use gtk::{gdk_pixbuf, glib::clone};
    use mpris::{Event, Metadata, PlaybackStatus, Player, PlayerFinder};

    use crate::{system, widgets::runtime};

    use super::*;

    #[derive(Debug, Default, Properties, CompositeTemplate)]
    #[template(file = "resources/ui/widgets/mpris.blp")]
    #[properties(wrapper_type = super::MprisWidget)]
    pub struct MprisWidget {
        #[property(get, set)]
        pub format: RefCell<String>,
        #[template_child]
        pub button: TemplateChild<gtk::Button>,
        #[template_child]
        pub song_title: TemplateChild<gtk::Label>,
        #[template_child]
        pub status: TemplateChild<gtk::Image>,
        #[template_child]
        pub cover: TemplateChild<gtk::Image>,

        pub current_player: RwLock<String>,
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
                        if let Ok(Some(image_bytes)) = rx.recv().await
                            && let Ok(texture) =
                                gtk::gdk::Texture::from_bytes(&glib::Bytes::from(&image_bytes))
                        {
                            cover.set_paintable(Some(&texture));
                        } else {
                            cover.set_icon_name(Some("audio-x-generic-symbolic"));
                        }
                    }
                ));
            } else {
                self.cover.set_icon_name(Some("audio-x-generic-symbolic"));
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

        fn init_listener(&self) {
            let listen_rx = backend::run();
            // Updates the widget
            glib::spawn_future_local(clone!(
                #[strong(rename_to=this)]
                self.obj(),
                async move {
                    while let Ok(event) = listen_rx.recv().await {
                        match event {
                            backend::Event::Destroyed => this.set_visible(false),
                            backend::Event::Created(status, metadata) => {
                                this.set_visible(true);
                                this.imp().update_status(status);
                                if let Some(metadata) = metadata {
                                    this.imp().update_metadata(&metadata);
                                }
                            }
                            backend::Event::MprisEvent(event) => match event {
                                Event::TrackChanged(metadata) => {
                                    this.imp().update_metadata(&metadata)
                                }
                                Event::Paused => this.imp().update_status(PlaybackStatus::Paused),
                                Event::Playing => this.imp().update_status(PlaybackStatus::Playing),
                                Event::Stopped => this.set_visible(false),
                                Event::PlayerShutDown => this.set_visible(false),
                                _ => (),
                            },
                        }
                    }
                }
            ));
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
            self.init_listener();
            self.button.connect_clicked(clone!(
                #[strong(rename_to=this)]
                self.obj(),
                move |_| {
                    let current_player = this.imp().current_player.read().unwrap().clone();
                    let finder = PlayerFinder::new().unwrap();
                    if let Ok(player) = finder.find_by_name(&current_player) {
                        player.play_pause().unwrap();
                    } else if let Ok(player) = finder.find_active() {
                        player.play_pause().unwrap();
                    }
                }
            ));
        }

        fn dispatch_properties_changed(&self, p: &[glib::ParamSpec]) {
            for s in p {
                if s.name() == "format" {
                    //self.update_init();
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
