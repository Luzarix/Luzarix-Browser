//! H.264 Annex-B access units: NAL units after `00 00 01` / `00 00 00 01` start codes, and the WebCodecs codec
//! string of a stream from its sequence parameter set.

/// NAL unit type of an IDR picture.
pub const NAL_IDR: u8 = 5;
/// NAL unit type of a sequence parameter set.
pub const NAL_SPS: u8 = 7;
/// NAL unit type of a picture parameter set.
pub const NAL_PPS: u8 = 8;

/// The NAL units of an access unit, each from its header byte to the next start code.
pub fn nal_units(unit: &[u8]) -> Vec<&[u8]> {
    let mut starts = Vec::new();
    let mut i = 0;
    while i + 3 <= unit.len() {
        if unit[i] == 0 && unit[i + 1] == 0 && unit[i + 2] == 1 {
            starts.push(i + 3);
            i += 3;
        } else {
            i += 1;
        }
    }
    let mut units = Vec::with_capacity(starts.len());
    for (index, &start) in starts.iter().enumerate() {
        let mut end = starts.get(index + 1).map_or(unit.len(), |next| next - 3);
        // A four-byte start code leaves one zero before the next start.
        while end > start && unit[end - 1] == 0 && index + 1 < starts.len() {
            end -= 1;
        }
        units.push(&unit[start..end]);
    }
    units
}

/// The types of the NAL units of an access unit.
pub fn nal_types(unit: &[u8]) -> Vec<u8> {
    nal_units(unit)
        .into_iter()
        .filter_map(|nal| nal.first().map(|header| header & 0x1f))
        .collect()
}

/// How many pictures the stream holds. An encoder may cut a picture into several slices (each its own NAL unit of type
/// 1 or 5); only the slice that starts at the first macroblock (`first_mb_in_slice == 0`, a set first bit after the
/// header byte) begins a picture.
pub fn picture_count(stream: &[u8]) -> usize {
    nal_units(stream)
        .into_iter()
        .filter(|nal| matches!(nal.first().map(|header| header & 0x1f), Some(1 | NAL_IDR)))
        .filter(|nal| nal.get(1).is_some_and(|byte| byte & 0x80 != 0))
        .count()
}

/// Whether the access unit holds an IDR picture.
pub fn is_key(unit: &[u8]) -> bool {
    nal_types(unit).contains(&NAL_IDR)
}

/// `avc1.PPCCLL` (profile, constraint flags, level in hex) from the unit's sequence parameter set, if it has one.
pub fn codec_string(unit: &[u8]) -> Option<String> {
    let sps = nal_units(unit)
        .into_iter()
        .find(|nal| nal.first().is_some_and(|header| header & 0x1f == NAL_SPS))?;
    let [_, profile, constraints, level, ..] = *sps else {
        return None;
    };
    Some(format!("avc1.{profile:02x}{constraints:02x}{level:02x}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    const UNIT: [u8; 21] = [
        0, 0, 0, 1, 0x67, 0x4d, 0x40, 0x28, 0, 0, 0, 1, 0x68, 0xee, 0, 0, 1, 0x65, 0x88, 0x84, 0,
    ];

    #[test]
    fn units_and_types_are_found() {
        assert_eq!(nal_types(&UNIT), vec![NAL_SPS, NAL_PPS, NAL_IDR]);
        let units = nal_units(&UNIT);
        assert_eq!(units[0], &[0x67, 0x4d, 0x40, 0x28]);
        assert_eq!(units[1], &[0x68, 0xee]);
        assert_eq!(
            units[2],
            &[0x65, 0x88, 0x84, 0],
            "the last unit keeps its trailing byte"
        );
        assert!(is_key(&UNIT));
        assert!(!is_key(&[0, 0, 1, 0x41, 0x9a]));
    }

    #[test]
    fn a_picture_cut_into_slices_counts_once() {
        // An IDR in two slices (the second starts at macroblock 12), then a P picture in one slice.
        let stream = [
            0, 0, 0, 1, 0x67, 0x4d, 0, 0, 0, 1, 0x65, 0x88, 0x84, 0, 0, 1, 0x65, 0x0e, 0x41, 0, 0,
            1, 0x41, 0x9a, 0x02,
        ];
        assert_eq!(nal_types(&stream), vec![NAL_SPS, NAL_IDR, NAL_IDR, 1]);
        assert_eq!(picture_count(&stream), 2);
        assert_eq!(picture_count(&[]), 0);
    }

    #[test]
    fn the_codec_string_comes_from_the_sps() {
        assert_eq!(codec_string(&UNIT).as_deref(), Some("avc1.4d4028"));
        assert_eq!(codec_string(&[0, 0, 1, 0x41, 0x9a]), None);
        assert_eq!(codec_string(&[0, 0, 1, 0x67, 0x4d]), None, "a cut SPS");
    }
}
