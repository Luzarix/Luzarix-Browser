//! Audio, media devices, battery, touch, storage and theme by device class.

use lb_api::methods::fingerprint::generate::DeviceClass;
use serde_json::{Value, json};

use crate::random::Draws;

/// The parts of the model that depend only on the class.
pub fn parts(class: DeviceClass, draws: &mut Draws) -> Value {
    let laptop = class == DeviceClass::Laptop;
    let battery = if laptop {
        json!({"level_percent": draws.between(35, 100), "charging": draws.chance(0.5)})
    } else {
        json!("none")
    };
    let storage = if laptop {
        [256, 512, 1024][draws.between(0, 2) as usize]
    } else {
        [512, 1024, 2048][draws.between(0, 2) as usize]
    };
    json!({
        "audio": {"sample_rate": 48000, "max_channel_count": 2},
        "media_devices": {"cameras": if laptop || draws.chance(0.4) { 1 } else { 0 }, "microphones": 1, "speakers": 1},
        "battery": battery,
        "touch_points": 0,
        "storage_gb": storage,
        "theme": {"color_scheme": if draws.chance(0.3) { "dark" } else { "light" }},
    })
}
