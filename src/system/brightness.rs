use std::process::Command;

/// Returns Some(brightness) if brightnessctl is found and returns a value, otherwise None
pub async fn get() -> Option<f32> {
    let result_get = Command::new("brightnessctl").args(["get"]).output();
    let result_max = Command::new("brightnessctl").args(["max"]).output();
    if let Ok(output_get) = result_get
        && let Ok(output_max) = result_max
    {
        let get = String::from_utf8(output_get.stdout)
            .expect("brightnessctl failed unexpectedly")
            .trim_end()
            .parse::<f32>();
        let max = String::from_utf8(output_max.stdout)
            .expect("brightnessctl failed unexpectedly")
            .trim_end()
            .parse::<f32>();
        if let Ok(get) = get
            && let Ok(max) = max
        {
            Some(get / max)
        } else {
            None
        }
    } else {
        None
    }
}

/// Sets brightness
pub fn set_brightness(val: f64) {
    Command::new("brightnessctl")
        .args(["set", &format!("{}%", val * 100.)])
        .spawn()
        .unwrap()
        .wait()
        .unwrap();
}
