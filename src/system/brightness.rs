use std::{
    fs,
    path::PathBuf,
    process::{Command, Stdio},
    time::Duration,
};

use futures::StreamExt;
use inotify::{Inotify, WatchMask};

use async_channel::Receiver;
use tokio::runtime::Runtime;

const REFRESH_RATE: u64 = 500;

/// Returns Some(brightness) if brightnessctl is found and returns a value, otherwise None
pub async fn get() -> Option<f32> {
    if let Some(entry) = get_device() {
        let val = fs::read_to_string(entry.join("brightness"))
            .unwrap()
            .trim_end()
            .parse::<f32>()
            .unwrap();
        let max = fs::read_to_string(entry.join("max_brightness"))
            .unwrap()
            .trim_end()
            .parse::<f32>()
            .unwrap();
        Some(val / max)
    } else {
        None
    }
}

/// Returns the path of the first backlight device or None if there are no devices.
/// ~~you can tell i don't know how to use Result lmaoo~~
fn get_device() -> Option<PathBuf> {
    if let Ok(dir) = fs::read_dir("/sys/class/backlight") {
        for entry in dir {
            if let Ok(entry) = entry {
                return Some(entry.path());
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
        if let Some(entry) = get_device() {
            let rt = Runtime::new().unwrap();
            let inotify = Inotify::init().expect("Error while initializing inotify instance");
            let max = fs::read_to_string(entry.join("max_brightness"))
                .unwrap()
                .trim_end()
                .parse::<f32>()
                .unwrap();
            inotify
                .watches()
                .add(
                    entry.join("brightness"),
                    WatchMask::MODIFY | WatchMask::CLOSE,
                )
                .expect("Failed to add file watch");
            rt.block_on(async move {
                let mut buffer = [0; 128];
                let stream = inotify
                    .into_event_stream(&mut buffer)
                    .expect("Error converting to stream");
                futures::pin_mut!(stream);
                while stream.next().await.is_some() {
                    let val = fs::read_to_string(entry.join("brightness"))
                        .unwrap()
                        .trim_end()
                        .parse::<f32>()
                        .unwrap();
                    tx.send_blocking(val / max).unwrap();
                }
            });
        }
    });
    rx
}
