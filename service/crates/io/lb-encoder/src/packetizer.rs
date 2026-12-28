//! Messages of a video stream (`docs/reference/frames.md`, "Video stream"): a JSON `config` text message before the first
//! frame and on every size change — what WebCodecs' `VideoDecoder.configure` takes —, then one binary message per
//! access unit: a 16-byte header (version, flags, index, time) and the Annex-B bytes.

use serde::{Deserialize, Serialize};

use crate::encoder::EncodedUnit;

/// Version of the binary header.
pub const VERSION: u8 = 1;
/// Bytes of the binary header.
pub const HEADER: usize = 16;
/// Header flag: a key frame (a decoder can start here).
pub const FLAG_KEY: u8 = 1;

/// The `config` message.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StreamConfig {
    /// Always `config`.
    #[serde(rename = "type")]
    pub kind: String,
    /// WebCodecs codec string (`avc1.4d4028`).
    pub codec: String,
    /// Coded width.
    pub width: u32,
    /// Coded height.
    pub height: u32,
    /// Frames per second at most.
    pub fps: u32,
    /// The encoder's name.
    pub encoder: String,
    /// Whether it is a hardware encoder.
    pub hardware: bool,
}

impl StreamConfig {
    /// The text message.
    pub fn to_json(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }
}

/// What a stream hands its sink.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StreamMessage {
    /// Before the first unit and on every size change.
    Config(StreamConfig),
    /// One access unit, the `index`-th of the stream.
    Unit {
        /// Units sent before this one.
        index: u32,
        /// The unit.
        unit: EncodedUnit,
    },
}

impl StreamMessage {
    /// The WebSocket form: text for `config`, binary for a unit.
    pub fn to_bytes(&self) -> Vec<u8> {
        match self {
            StreamMessage::Config(config) => config.to_json().into_bytes(),
            StreamMessage::Unit { index, unit } => unit_message(*index, unit),
        }
    }
}

/// The binary message of `unit`.
pub fn unit_message(index: u32, unit: &EncodedUnit) -> Vec<u8> {
    let mut out = Vec::with_capacity(HEADER + unit.data.len());
    out.push(VERSION);
    out.push(if unit.key { FLAG_KEY } else { 0 });
    out.extend_from_slice(&[0, 0]);
    out.extend_from_slice(&index.to_le_bytes());
    out.extend_from_slice(&unit.time_us.to_le_bytes());
    out.extend_from_slice(&unit.data);
    out
}

/// Reads a binary message back: `(index, unit)`, `None` when it is not one of version 1.
pub fn parse_unit_message(message: &[u8]) -> Option<(u32, EncodedUnit)> {
    if message.len() < HEADER || message[0] != VERSION {
        return None;
    }
    let index = u32::from_le_bytes(message[4..8].try_into().ok()?);
    let time_us = u64::from_le_bytes(message[8..16].try_into().ok()?);
    Some((
        index,
        EncodedUnit {
            data: message[HEADER..].to_vec(),
            time_us,
            key: message[1] & FLAG_KEY != 0,
        },
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_unit_message_has_the_documented_header() {
        let unit = EncodedUnit {
            data: vec![0, 0, 0, 1, 0x65, 0x88],
            time_us: 0x0102_0304_0506,
            key: true,
        };
        let message = unit_message(7, &unit);
        assert_eq!(
            &message[..HEADER],
            &[1, 1, 0, 0, 7, 0, 0, 0, 6, 5, 4, 3, 2, 1, 0, 0]
        );
        assert_eq!(&message[HEADER..], &unit.data[..]);
        assert_eq!(parse_unit_message(&message), Some((7, unit)));
        assert_eq!(parse_unit_message(&message[..10]), None);
    }

    #[test]
    fn the_config_message_is_what_webcodecs_needs() {
        let config = StreamConfig {
            kind: "config".into(),
            codec: "avc1.4d4028".into(),
            width: 1920,
            height: 1080,
            fps: 30,
            encoder: "H264 Encoder MFT".into(),
            hardware: false,
        };
        let json: serde_json::Value = serde_json::from_str(&config.to_json()).expect("json");
        assert_eq!(json["type"], "config");
        assert_eq!(json["codec"], "avc1.4d4028");
        assert_eq!(
            (json["width"].as_u64(), json["height"].as_u64()),
            (Some(1920), Some(1080))
        );
    }
}
