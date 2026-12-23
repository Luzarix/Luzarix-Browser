//! The owner-device records in `data/` are exactly what the converter makes of the collector samples
//! (`tools/collector/samples/`). `LB_WRITE_CATALOG=1` rewrites them.

use std::path::{Path, PathBuf};

use lb_catalog::collected::{Device, Records, records};
use lb_profile_schema::device::os::OsName;
use serde_json::{Value, json};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).to_path_buf()
}

fn samples() -> Vec<(PathBuf, Device)> {
    let sample = root().join("../../../../tools/collector/samples/owner-pc-gtx1660.json");
    let device = Device {
        os: OsName::Windows,
        os_prefix: "windows-11".into(),
        classes: vec!["desktop".into()],
        reference: "owner's PC: NVIDIA GeForce GTX 1660, Windows 11, Chrome for Testing 158.0.8127.107 (tools/collector)".into(),
    };
    vec![(sample, device)]
}

fn file(kind: &str, records: Vec<Value>) -> String {
    let mut text = serde_json::to_string_pretty(
        &json!({"format": "lb-catalog/1", "kind": kind, "records": records}),
    )
    .expect("json");
    text.push('\n');
    text
}

fn expected() -> Vec<(&'static str, String)> {
    let converted: Vec<Records> = samples()
        .iter()
        .map(|(path, device)| {
            records(&std::fs::read_to_string(path).expect("sample"), device).expect("records")
        })
        .collect();
    vec![
        (
            "gpu_sets",
            file(
                "gpu_sets",
                converted
                    .iter()
                    .map(|r| serde_json::to_value(&r.gpu).expect("gpu"))
                    .collect(),
            ),
        ),
        (
            "voice_sets",
            file(
                "voice_sets",
                converted
                    .iter()
                    .filter_map(|r| r.voices.as_ref())
                    .map(|v| serde_json::to_value(v).expect("voices"))
                    .collect(),
            ),
        ),
        (
            "codecs",
            file(
                "codecs",
                converted
                    .iter()
                    .map(|r| serde_json::to_value(&r.codecs).expect("codecs"))
                    .collect(),
            ),
        ),
        (
            "keyboard_layouts",
            file(
                "keyboard_layouts",
                converted
                    .iter()
                    .filter_map(|r| r.keyboard.as_ref())
                    .map(|k| serde_json::to_value(k).expect("keyboard"))
                    .collect(),
            ),
        ),
    ]
}

#[test]
fn owner_device_records_match_the_samples() {
    let write = std::env::var_os("LB_WRITE_CATALOG").is_some();
    for (kind, text) in expected() {
        let path = root().join("data").join(kind).join("owner-devices.json");
        if write {
            std::fs::create_dir_all(path.parent().expect("folder")).expect("folder");
            std::fs::write(&path, &text).expect("write");
        }
        let stored = std::fs::read_to_string(&path)
            .unwrap_or_default()
            .replace("\r\n", "\n");
        assert_eq!(
            stored, text,
            "{kind}: run with LB_WRITE_CATALOG=1 to refresh"
        );
    }
}

#[test]
fn the_sample_gives_a_windows_d3d11_gpu() {
    let (path, device) = &samples()[0];
    let converted =
        records(&std::fs::read_to_string(path).expect("sample"), device).expect("records");
    assert_eq!(converted.gpu.id.0, "nvidia-geforce-gtx-1660-d3d11-win11");
    assert!(converted.gpu.unmasked_renderer.contains("D3D11"));
    assert_eq!(converted.voices.expect("voices").id.0, "windows-11/en-US");
    assert_eq!(converted.keyboard.expect("keyboard").id.0, "windows/en-US");
}

#[test]
fn video_memory_goes_from_the_sample_into_the_set() {
    let (path, device) = &samples()[0];
    let text = std::fs::read_to_string(path).expect("sample");
    let with = records(&text, device).expect("records");
    assert_eq!(with.gpu.vram_mb, Some(5966));
    let mut value: Value = serde_json::from_str(&text).expect("json");
    value.as_object_mut().expect("object").remove("vram_mb");
    let without = records(&value.to_string(), device).expect("records");
    assert_eq!(without.gpu.vram_mb, None);
    let stored = serde_json::to_value(&without.gpu).expect("gpu");
    assert!(
        stored.get("vram_mb").is_none(),
        "an unknown size is not written"
    );
}

#[test]
fn names_come_out_of_renderer_strings() {
    use lb_catalog::collected::{gpu_name, layout_name};
    let d3d =
        "ANGLE (NVIDIA, NVIDIA GeForce GTX 1660 (0x00002184) Direct3D11 vs_5_0 ps_5_0, D3D11)";
    assert_eq!(gpu_name(d3d), "NVIDIA GeForce GTX 1660");
    assert_eq!(
        gpu_name("ANGLE (Apple, ANGLE Metal Renderer: Apple M3, Unspecified Version)"),
        "Apple M3"
    );
    let keys: std::collections::BTreeMap<String, String> =
        [("KeyQ", "й"), ("KeyW", "ц"), ("KeyY", "н")]
            .iter()
            .map(|(c, k)| (c.to_string(), k.to_string()))
            .collect();
    assert_eq!(layout_name(&keys), "ru-RU");
}
