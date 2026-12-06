//! The answer to the parity collector (`lb-parity`): the signals of a plausible Windows desktop, the same in every
//! window mode — what the real engine must also give in `visible` and `offscreen`.

use serde_json::{Value, json};

/// Marker of the collector script.
pub(crate) const COLLECTOR_MARK: &str = "lb-parity collector";

/// The collector's result.
pub(crate) fn signals() -> Value {
    json!({
        "navigator": {
            "userAgent": "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/158.0.0.0 Safari/537.36",
            "platform": "Win32", "vendor": "Google Inc.", "language": "en-US", "languages": ["en-US", "en"],
            "hardwareConcurrency": 6, "deviceMemory": 8, "maxTouchPoints": 0, "webdriver": false,
            "pdfViewerEnabled": true, "cookieEnabled": true, "doNotTrack": null
        },
        "screen": {"width": 1920, "height": 1080, "availWidth": 1920, "availHeight": 1032, "colorDepth": 24},
        "window": {"outerWidth": 1920, "outerHeight": 1032, "innerWidth": 1920, "innerHeight": 945, "devicePixelRatio": 1},
        "mediaQueries": {"(pointer: fine)": true, "(hover: hover)": true, "(prefers-color-scheme: dark)": false},
        "focus": {"hasFocus": true, "visibilityState": "visible", "hidden": false},
        "animationFrameRate": 60,
        "timerDrift": 1.2,
        "permissions": {"geolocation": "prompt", "notifications": "prompt"},
        "webgl": {"vendor": "Google Inc. (NVIDIA)", "renderer": "ANGLE (NVIDIA, NVIDIA GeForce GTX 1660 Direct3D11 vs_5_0 ps_5_0, D3D11)"},
        "fonts": ["Arial", "Calibri", "Segoe UI"],
        "canvasHash": "5f2a91c3",
        "audioHash": "124.0434752731"
    })
}
