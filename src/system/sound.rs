use alsa::{
    Mixer, PollDescriptors,
    mixer::{Selem, SelemChannelId},
    poll::{self, Flags},
};

use std::error::Error;

use crate::{bus, system::SystemModule};

/// Gets the default mixer. Throws an error if it doesn't exist (this means you probably don't have ALSA installed)
macro_rules! mixer {
    () => {
        match Mixer::new("default", false) {
            Ok(m) => Ok(m),
            Err(_) => Err(AlsaError::Mixer),
        }
    };
}

/// Finds the first selem with a playback volume in a mixer. Assumes this is the "default"
/// e.g. this reflects the actual output volume. I don't know how alsa works.
/// You must have a speaker of some kind or else this'll crap out
macro_rules! sink {
    ($m: expr) => {
        match $m
            .iter()
            .flat_map(|e| Selem::new(e))
            .find(|s| s.has_playback_volume())
        {
            Some(m) => Ok(m),
            None => Err(AlsaError::Sink),
        }
    };
}

/// Finds the first selem with a capture volume in a mixer. Assumes this is the "default"
/// e.g. this reflects the actual mic volume. I don't know how alsa works. Throws None if
/// there's no microphone/input
macro_rules! source {
    ($m: expr) => {
        $m.iter()
            .flat_map(|e| Selem::new(e))
            .find(|s| s.has_capture_volume())
    };
}

#[derive(Copy, Clone, Default)]
pub struct VolumeStats {
    pub volume: f64,
    pub muted: bool,
    pub in_use: bool,
}

#[derive(Debug)]
pub enum AlsaError {
    Mixer,
    Sink,
}

impl Error for AlsaError {}

impl std::fmt::Display for AlsaError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AlsaError::Mixer => f.write_str("AlsaError: Could not find a mixer named `default`."),
            AlsaError::Sink => f.write_str(
                "AlsaError: Could not find the default (first) sink for the default mixer.",
            ),
        }?;
        f.write_str(" [ Hint: Do you have ALSA installed? On PipeWire/PulseAudio systems, install pipewire-alsa or pw-alsa. ]")
    }
}

pub struct VolumeModule;

impl VolumeModule {
    fn try_get() -> Result<(VolumeStats, Option<VolumeStats>), AlsaError> {
        let mixer = mixer!()?;
        // Sink stats
        let sink = sink!(mixer)?;
        let vol = {
            let max = sink.get_playback_volume_range().1 as f64;
            let raw_vol = sink
                .get_playback_volume(SelemChannelId::mono())
                .expect("Could not get volume");
            raw_vol as f64 / max
        };
        let mute = sink
            .get_playback_switch(SelemChannelId::mono())
            .expect("Could not get volume")
            == 0;
        // Mic stats
        let mic_stats = if let Some(selem) = source!(mixer) {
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
        Ok((
            VolumeStats {
                volume: vol,
                muted: mute,
                in_use: true,
            },
            mic_stats,
        ))
    }

    fn try_set(val: (VolumeStats, Option<VolumeStats>)) -> Result<(), AlsaError> {
        // Sets sink volume
        let mixer = mixer!()?;
        let sink = sink!(mixer)?;
        let max = sink.get_playback_volume_range().1 as f64;
        sink.set_playback_volume_all((val.0.volume * max) as i64)
            .unwrap();
        // Set source volume
        if let Some(source) = source!(mixer)
            && let Some(cfg) = val.1
        {
            let max = source.get_capture_volume_range().1 as f64;
            sink.set_capture_volume_all((cfg.volume * max) as i64)
                .unwrap();
        }
        Ok(())
    }
}

impl SystemModule for VolumeModule {
    type ReturnType = (VolumeStats, Option<VolumeStats>);

    bus!(VolumeModule);

    fn get() -> Option<Self::ReturnType> {
        Self::try_get().ok()
    }

    fn set(val: Self::ReturnType) {
        match Self::try_set(val) {
            Err(e) => println!("[warn] Could not set sound stats: {e}"),
            _ => (),
        }
    }

    fn init() {
        std::thread::spawn(|| {
            let mixer = mixer!().unwrap();
            let sink = sink!(mixer).unwrap();
            let source = source!(mixer);
            let mut pollfds = mixer.get().unwrap();

            // Listen for mixer changes
            while let Ok(p) = poll::poll(&mut pollfds, 100) {
                if let Ok(events) = mixer.revents(&pollfds)
                    && events == Flags::IN
                    && p > 0
                {
                    mixer.handle_events().unwrap();

                    let max = sink.get_playback_volume_range().1 as f64;
                    let vol = sink.get_playback_volume(SelemChannelId::mono()).unwrap() as f64;

                    let mic_stats = if let Some(selem_source) = &source {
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

                    let _ = Self::bus().send((
                        VolumeStats {
                            volume: vol / max,
                            muted: sink.get_playback_switch(SelemChannelId::mono()).unwrap() == 0,
                            in_use: true,
                        },
                        mic_stats,
                    ));
                }
            }
        });
    }
}
