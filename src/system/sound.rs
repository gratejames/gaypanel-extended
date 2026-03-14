use std::process::Command;

pub struct VolumeStats {
    pub volume: f32,
    pub muted: bool,
}

/// Returns the volume of the default sink
pub async fn get_volume() -> (VolumeStats, Option<VolumeStats>) {
    let result_sink = Command::new("wpctl")
        .args(["get-volume", "@DEFAULT_AUDIO_SINK@"])
        .output();
    let result_source = Command::new("wpctl")
        .args(["get-volume", "@DEFAULT_AUDIO_SOURCE@"])
        .output();
    if let Ok(output) = result_sink {
        let stdout = String::from_utf8(output.stdout).expect("wpctl failed unexpectedly");
        let source = if let Ok(output_source) = result_source {
            let stdout =
                String::from_utf8(output_source.stdout).expect("wpctl failed unexpectedly");
            Some(VolumeStats {
                volume: stdout[8..12].parse::<f32>().unwrap(),
                muted: stdout.contains("[MUTED]"),
            })
        } else {
            None
        };
        (
            VolumeStats {
                volume: stdout[8..12].parse::<f32>().unwrap(),
                muted: stdout.contains("[MUTED]"),
            },
            source,
        )
    } else {
        panic!("Failed to get device volume with WirePlumber (wpctl). Is it installed?")
    }
}

/// Sets the volume of the main sink
pub fn set_volume_sink(vol: f64) {
    Command::new("wpctl")
        .args(["set-volume", "@DEFAULT_AUDIO_SINK@", &vol.to_string()])
        .spawn()
        .unwrap()
        .wait()
        .unwrap();
}
