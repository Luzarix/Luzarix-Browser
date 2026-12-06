//! Real encodes with Media Foundation (Windows client editions have it; a server without it skips): the hardware
//! encoder of the host when there is one and the software one give Annex-B units, parameter sets before the first
//! key frame, times of the frames, key frames on request.

#![cfg(windows)]

use lb_encoder::annexb::{NAL_IDR, NAL_PPS, NAL_SPS, codec_string, nal_types};
use lb_encoder::convert::bgrx_to_nv12;
use lb_encoder::{EncodedUnit, EncoderError, EncoderSettings, VideoEncoder};

fn frames(encoder: &mut VideoEncoder, count: u8, key_at: &[u8]) -> Vec<EncodedUnit> {
    let mut nv12 = Vec::new();
    let mut units = Vec::new();
    for i in 0..count {
        let pixels = vec![i.wrapping_mul(20); 320 * 240 * 4];
        bgrx_to_nv12(&pixels, 320, 240, 320 * 4, &mut nv12);
        let time_us = u64::from(i) * 33_333;
        units.extend(
            encoder
                .encode(&nv12, time_us, key_at.contains(&i))
                .expect("encode"),
        );
    }
    units
}

fn check(encoder: Result<VideoEncoder, EncoderError>) {
    lb_platform::crash_report::install();
    let mut encoder = match encoder {
        Ok(encoder) => encoder,
        Err(EncoderError::Unavailable(why)) => {
            eprintln!("skipped: {why}");
            return;
        }
        Err(e) => panic!("{e}"),
    };
    let units = frames(&mut encoder, 20, &[0, 12]);
    assert!(
        units.len() >= 15,
        "{} units from 20 frames ({encoder:?})",
        units.len()
    );
    let first = nal_types(&units[0].data);
    assert!(
        first.starts_with(&[NAL_SPS, NAL_PPS]) || first.contains(&NAL_SPS),
        "parameter sets first: {first:?}"
    );
    assert!(units[0].key && first.contains(&NAL_IDR));
    assert!(codec_string(&units[0].data).is_some_and(|codec| codec.starts_with("avc1.")));
    let times: Vec<u64> = units.iter().map(|unit| unit.time_us).collect();
    assert!(
        times.windows(2).all(|pair| pair[0] < pair[1]),
        "times {times:?}"
    );
    assert_eq!(times[0], 0);
    let keys = units.iter().filter(|unit| unit.key).count();
    assert!(
        keys >= 2,
        "the key frame asked at frame 12 came ({keys} key frames)"
    );
}

#[test]
fn the_hosts_encoder_gives_annex_b_units() {
    check(VideoEncoder::open(EncoderSettings::for_size(320, 240, 30)));
}

#[test]
fn the_software_encoder_gives_annex_b_units() {
    check(VideoEncoder::open_software(EncoderSettings::for_size(
        320, 240, 30,
    )));
}
