use adw::prelude::*;
use adw::subclass::prelude::*;
use glib::Properties;
use gtk::CompositeTemplate;
use gtk::glib;
use std::cell::RefCell;

mod imp {
    use std::sync::RwLock;

    use doobs_mpris::types::Metadata;
    use gtk::glib::clone;
    use spikeadw::marquee;

    use crate::{
        core::{Module, dbus::Mpris},
        setup_css,
    };

    use super::*;

    type Event = <Mpris as Module>::Event;
    type Action = <Mpris as Module>::Action;

    #[derive(Debug, Default, Properties, CompositeTemplate)]
    #[template(file = "resources/ui/widgets/mpris.blp")]
    #[properties(wrapper_type = super::MprisWidget)]
    pub struct MprisWidget {
        #[property(get, set)]
        pub format: RefCell<String>,
        #[template_child]
        pub button: TemplateChild<gtk::Button>,
        #[template_child]
        pub song_title: TemplateChild<marquee::Marquee>,
        #[template_child]
        pub status: TemplateChild<gtk::Image>,
        #[template_child]
        pub cover: TemplateChild<gtk::Image>,

        pub current_player: RwLock<String>,
    }

    impl MprisWidget {
        fn handle_event(&self, event: Event) {
            match event {
                Event::Destroyed => self.obj().set_visible(false),
                Event::Created => {
                    self.obj().set_visible(true);
                }
                Event::Pause => self.update_status(Event::Pause),
                Event::Play => self.update_status(Event::Play),
                Event::Stop => self.update_status(Event::Stop),
                Event::Metadata(ref metadata) => self.update_metadata(metadata),
            }
        }

        fn update_metadata(&self, metadata: &Metadata) {
            let format = self
                .format
                .borrow()
                .replace("{title}", &metadata.title().unwrap_or_default())
                .replace(
                    "{artist}",
                    &metadata
                        .artists()
                        .unwrap_or(vec!["Unknown".to_string()])
                        .join(", "),
                );
            self.song_title.set_label(format);
            // URI might be a file or external uri. Use reqwest to pull it
            if let Some(uri) = metadata.art_url() {
                let uri = uri.to_string();
                glib::spawn_future_local(clone!(
                    #[strong(rename_to=cover)]
                    self.cover,
                    async move {
                        let image_data = gtk::gio::spawn_blocking(move || {
                            if uri.starts_with("file://") {
                                std::fs::read(uri.replace("file://", "")).ok()
                            } else if let Ok(rq) = reqwest::blocking::get(uri) {
                                rq.bytes().map(|b| b.to_vec()).ok()
                            } else {
                                None
                            }
                        })
                        .await
                        .ok()
                        .flatten();
                        if let Some(bytes) = image_data
                            && let Ok(texture) =
                                gtk::gdk::Texture::from_bytes(&glib::Bytes::from(&bytes))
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

        fn update_status(&self, status: Event) {
            self.status.set_icon_name(Some(match status {
                Event::Pause => "media-playback-pause-symbolic",
                Event::Play => "media-playback-start-symbolic",
                _ => "media-playback-stop-symbolic",
            }));
            self.button.remove_css_class("paused");
            self.button.remove_css_class("playing");
            self.button.remove_css_class("stopped");
            self.button.add_css_class(match status {
                Event::Pause => "paused",
                Event::Play => "playing",
                _ => "stopped",
            });
        }

        fn init_backend(&self) {
            let mut listen_rx = Mpris::rx();
            glib::spawn_future_local(clone!(
                #[strong(rename_to=this)]
                self.obj(),
                async move {
                    for item in Mpris::state().await {
                        this.imp().handle_event(item);
                    }
                    loop {
                        this.imp().handle_event(match listen_rx.recv().await {
                            Err(tokio::sync::broadcast::error::RecvError::Closed) => break,
                            Err(_) => continue,
                            Ok(e) => e,
                        });
                    }
                }
            ));
            // Connect button
            self.button.connect_clicked(move |_| {
                glib::spawn_future_local(async move {
                    Mpris::act(Action::PlayPause).await;
                });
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
            self.obj().set_visible(false);
            self.init_backend();
        }

        fn dispatch_properties_changed(&self, p: &[glib::ParamSpec]) {
            for s in p {
                if s.name() == "format" {
                    //self.update_init();
                }
                if s.name() == "css-classes" {
                    setup_css!(self);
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
