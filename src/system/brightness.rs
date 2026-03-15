use std::{
    fs,
    process::{Command, Stdio},
    time::Duration,
};

use async_channel::Receiver;

const REFRESH_RATE: u64 = 500;

/// Returns Some(brightness) if brightnessctl is found and returns a value, otherwise None
pub async fn get() -> Option<f32> {
    if let Ok(dir) = fs::read_dir("/sys/class/backlight") {
        for entry in dir {
            if let Ok(entry) = entry {
                let val = fs::read_to_string(entry.path().join("brightness"))
                    .unwrap()
                    .trim_end()
                    .parse::<f32>()
                    .unwrap();
                let max = fs::read_to_string(entry.path().join("max_brightness"))
                    .unwrap()
                    .trim_end()
                    .parse::<f32>()
                    .unwrap();
                return Some(val / max);
            }
        }
    }
    None
}

/// Sets brightness
pub fn set_brightness(val: f64) {
    Command::new("brightnessctl")
        .args(["set", &format!("{}%", val * 100.)])
        .stdout(Stdio::null())
        .spawn()
        .unwrap()
        .wait()
        .unwrap();
}

/// Listens for brightness events
pub fn listen() -> Receiver<f32> {
    let (tx, rx) = async_channel::bounded(1);
    std::thread::spawn(move || {
        if let Ok(dir) = fs::read_dir("/sys/class/backlight") {
            for entry in dir {
                if let Ok(entry) = entry {
                    let max = fs::read_to_string(entry.path().join("max_brightness"))
                        .unwrap()
                        .trim_end()
                        .parse::<f32>()
                        .unwrap();
                    let mut read = fs::read_to_string(entry.path().join("brightness")).unwrap();
                    loop {
                        let new = fs::read_to_string(entry.path().join("brightness")).unwrap();
                        if new != read {
                            read = new;
                            let val = read.trim_end().parse::<f32>().unwrap();
                            tx.send_blocking(val / max).unwrap();
                        }
                        // Sleep
                        std::thread::sleep(Duration::from_millis(REFRESH_RATE));
                    }
                }
            }
        }
    });
    rx
}
