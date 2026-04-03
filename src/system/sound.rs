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
            == 1;
        // FIXME work on mic
        Some((
            VolumeStats {
                volume: vol,
                muted: mute,
                in_use: true,
            },
            None,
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
                    let payload = (
                        VolumeStats {
                            volume: vol / max,
                            muted: selem_sink
                                .get_playback_switch(SelemChannelId::mono())
                                .unwrap()
                                == 0,
                            in_use: true,
                        },
                        None,
                    );

                    Self::senders().read().unwrap().iter().for_each(|tx| {
                        tx.send_blocking(payload).unwrap();
                    });
                }
            }
        });
    }
}

fn is_mic_in_use() -> bool {
    let result = Command::new("wpctl").args(["status"]).output();
    if let Ok(output) = result {
        let stdout = String::from_utf8(output.stdout).expect("wpctl failed unexpectedly");
        let regex = regex::Regex::new(r"(?ms).*Audio.*input_.*\n.*Video.*").unwrap();
        regex.is_match(&stdout)
    } else {
        false
    }
}
