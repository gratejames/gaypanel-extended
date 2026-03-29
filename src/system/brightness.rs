use std::{fs, path::PathBuf};

use futures::StreamExt;
use inotify::{Inotify, WatchMask};

use async_channel::Receiver;
use tokio::runtime::Runtime;
use zbus::Connection;

use crate::{senders, system::SystemModule};

pub struct BrightnessModule;

impl SystemModule for BrightnessModule {
    type ReturnType = f64;

    senders!(BrightnessModule);

    fn get() -> Option<Self::ReturnType> {
        unreachable!("Use BrightnessModule::get_async() instead.");
    }

    fn set(_: Self::ReturnType) {
        unreachable!("Use BrightnessModule::set_async() instead.");
    }

    async fn get_async() -> Option<Self::ReturnType> {
        if let Some(entry) = get_device() {
            let val = fs::read_to_string(entry.join("brightness"))
                .unwrap()
                .trim_end()
                .parse::<f64>()
                .unwrap();
            let max = fs::read_to_string(entry.join("max_brightness"))
                .unwrap()
                .trim_end()
                .parse::<f64>()
                .unwrap();
            Some(val / max)
        } else {
            None
        }
    }

    async fn set_async(val: Self::ReturnType) {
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

    fn listen() {
        std::thread::spawn(move || {
            if let Some(entry) = get_device() {
                let rt = Runtime::new().unwrap();
                let inotify = Inotify::init().expect("Error while initializing inotify instance");
                let bright_path = entry.join("brightness");
                let max = fs::read_to_string(entry.join("max_brightness"))
                    .unwrap()
                    .trim_end()
                    .parse::<f64>()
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
                            .parse::<f64>()
                            .unwrap();
                        Self::senders().read().unwrap().iter().for_each(|tx| {
                            tx.send_blocking(val / max).unwrap();
                        });
                    }
                });
            }
        });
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
