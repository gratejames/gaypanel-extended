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
use zbus::Connection;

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
pub async fn set_brightness(val: f64) {
    let connection = Connection::system().await.unwrap();
    if let Some(device) = get_device() {
        let max = fs::read_to_string(device.join("max_brightness"))
            .unwrap()
            .trim_end()
            .parse::<f64>()
            .unwrap();
        connection
            .call_method(
                Some("org.freedesktop.login1"),
                "/org/freedesktop/login1/session/auto",
                Some("org.freedesktop.login1.Session"),
                "SetBrightness",
                &(
                    "backlight",
                    device.file_name().unwrap().to_str().unwrap(),
                    (val * max) as u32,
                ),
            )
            .await
            .unwrap();
    }
    connection.close().await.unwrap();
}

/// Listens for brightness events
pub fn listen() -> Receiver<f32> {
    let (tx, rx) = async_channel::bounded(1);
    std::thread::spawn(move || {
        if let Some(entry) = get_device() {
            let rt = Runtime::new().unwrap();
            let inotify = Inotify::init().expect("Error while initializing inotify instance");
            let bright_path = entry.join("brightness");
            let max = fs::read_to_string(entry.join("max_brightness"))
                .unwrap()
                .trim_end()
                .parse::<f32>()
                .unwrap();
            inotify
                .watches()
                .add(&bright_path, WatchMask::MODIFY)
                .expect("Failed to add file watch");
            rt.block_on(async move {
                let mut buffer = [0; 128];
                let stream = inotify
                    .into_event_stream(&mut buffer)
                    .expect("Error converting to stream");
                futures::pin_mut!(stream);
                while let Some(Ok(_)) = stream.next().await {
                    let val = fs::read_to_string(&bright_path)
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
