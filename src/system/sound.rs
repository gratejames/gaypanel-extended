use std::{
    io::{BufRead, BufReader},
    process::{Command, Stdio},
};

use alsa::{
    Mixer, PollDescriptors,
    mixer::{SelemChannelId, SelemId},
    poll::{self, Flags},
};
use futures::StreamExt;

use crate::{senders, system::SystemModule};

#[derive(Copy, Clone, Default)]
pub struct VolumeStats {
    pub volume: f64,
    pub muted: bool,
    pub in_use: bool,
}

pub struct VolumeModule;

impl SystemModule for VolumeModule {
    type ReturnType = (VolumeStats, Option<VolumeStats>);

    senders!(VolumeModule);

    fn get() -> Option<Self::ReturnType> {
        let mixer = Mixer::new("default", false).unwrap();
        // Sink stats
        let selem = mixer.find_selem(&SelemId::new("Master", 0)).unwrap();
        let vol = {
            let max = selem.get_playback_volume_range().1 as f64;
            let raw_vol = selem
                .get_playback_volume(SelemChannelId::mono())
                .expect("Could not get volume");
            raw_vol as f64 / max
        };
        let mute = selem
            .get_playback_switch(SelemChannelId::mono())
            .expect("Could not get volume")
            == 0;
        // Mic stats
        let mic_stats = if let Some(selem) = mixer.find_selem(&SelemId::new("Capture", 0)) {
            let vol = {
                let max = selem.get_capture_volume_range().1 as f64;
                let raw_vol = selem
                    .get_capture_volume(SelemChannelId::mono())
                    .expect("Could not get volume");
                raw_vol as f64 / max
            };
            let mute = selem
                .get_capture_switch(SelemChannelId::mono())
                .expect("Could not get volume")
                == 0;
            Some(VolumeStats {
                volume: vol,
                muted: mute,
                in_use: true, // TODO check
            })
        } else {
            None
        };
        Some((
            VolumeStats {
                volume: vol,
                muted: mute,
                in_use: true,
            },
            mic_stats,
        ))
    }

    fn set(val: Self::ReturnType) {
        // Sets sink volume
        let mixer = Mixer::new("default", false).unwrap();
        let selem = mixer.find_selem(&SelemId::new("Master", 0)).unwrap();
        let max = selem.get_playback_volume_range().1 as f64;
        selem
            .set_playback_volume_all((val.0.volume * max) as i64)
            .unwrap();
        // FIXME set source volume
    }

    fn listen() {
        std::thread::spawn(|| {
            let mixer = Mixer::new("default", false).unwrap();
            let selem_sink = mixer.find_selem(&SelemId::new("Master", 0)).unwrap();
            let selem_source = mixer.find_selem(&SelemId::new("Capture", 0));
            let mut pollfds = mixer.get().unwrap();

            // Listen for mixer changes
            while let Ok(p) = poll::poll(&mut pollfds, 100) {
                if let Ok(events) = mixer.revents(&pollfds)
                    && events == Flags::IN
                    && p > 0
                {
                    mixer.handle_events().unwrap();

                    let max = selem_sink.get_playback_volume_range().1 as f64;
                    let vol = selem_sink
                        .get_playback_volume(SelemChannelId::mono())
                        .unwrap() as f64;

                    let mic_stats = if let Some(selem_source) = &selem_source {
                        let mic_max = selem_source.get_capture_volume_range().1 as f64;
                        let mic_vol = selem_source
                            .get_capture_volume(SelemChannelId::mono())
                            .unwrap() as f64;
                        Some(VolumeStats {
                            volume: mic_vol / mic_max,
                            muted: selem_source
                                .get_capture_switch(SelemChannelId::mono())
                                .unwrap()
                                == 0,
                            in_use: true, // TODO check
                        })
                    } else {
                        None
                    };

                    let payload = (
                        VolumeStats {
                            volume: vol / max,
                            muted: selem_sink
                                .get_playback_switch(SelemChannelId::mono())
                                .unwrap()
                                == 0,
                            in_use: true,
                        },
                        mic_stats,
                    );

                    Self::senders().read().unwrap().iter().for_each(|tx| {
                        tx.send_blocking(payload).unwrap();
                    });
                }
            }
        });
    }
}
