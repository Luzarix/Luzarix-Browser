//! Setting up a Media Foundation encoder: finding the MFT, its media types, CODECAPI values.

use windows::Win32::Media::MediaFoundation::{
    IMFActivate, IMFMediaType, IMFTransform, MF_MT_AVG_BITRATE, MF_MT_FRAME_RATE, MF_MT_FRAME_SIZE,
    MF_MT_INTERLACE_MODE, MF_MT_MAJOR_TYPE, MF_MT_MPEG2_PROFILE, MF_MT_SUBTYPE, MFCreateMediaType,
    MFMediaType_Video, MFT_CATEGORY_VIDEO_ENCODER, MFT_ENUM_FLAG_HARDWARE,
    MFT_ENUM_FLAG_SORTANDFILTER, MFT_ENUM_FLAG_SYNCMFT, MFT_FRIENDLY_NAME_Attribute,
    MFT_REGISTER_TYPE_INFO, MFTEnumEx, MFVideoFormat_H264, MFVideoFormat_NV12,
    MFVideoInterlace_Progressive, eAVEncH264VProfile_Main,
};
use windows::Win32::System::Com::CoTaskMemFree;
use windows::Win32::System::Variant::{VARIANT, VT_BOOL, VT_UI4};

use crate::encoder::EncoderSettings;
use crate::error::EncoderError;

pub(super) fn error(context: &str, e: windows::core::Error) -> EncoderError {
    EncoderError::Media(format!("{context}: {e}"))
}

pub(super) fn variant_u32(value: u32) -> VARIANT {
    let mut v = VARIANT::default();
    // SAFETY: a zeroed VARIANT gets a type tag and the matching union member; nothing is read before.
    unsafe {
        (*v.Anonymous.Anonymous).vt = VT_UI4;
        (*v.Anonymous.Anonymous).Anonymous.ulVal = value;
    }
    v
}

pub(super) fn variant_bool(value: bool) -> VARIANT {
    let mut v = VARIANT::default();
    // SAFETY: as in `variant_u32`; VARIANT_TRUE is -1.
    unsafe {
        (*v.Anonymous.Anonymous).vt = VT_BOOL;
        (*v.Anonymous.Anonymous).Anonymous.boolVal =
            windows::Win32::Foundation::VARIANT_BOOL(if value { -1 } else { 0 });
    }
    v
}

/// The first H.264 encoder MFT taking NV12 — a hardware (asynchronous) one or a synchronous one — with its name.
pub(super) fn find_encoder(hardware: bool) -> Result<(IMFTransform, String), EncoderError> {
    let input = MFT_REGISTER_TYPE_INFO {
        guidMajorType: MFMediaType_Video,
        guidSubtype: MFVideoFormat_NV12,
    };
    let output = MFT_REGISTER_TYPE_INFO {
        guidMajorType: MFMediaType_Video,
        guidSubtype: MFVideoFormat_H264,
    };
    let mut list: *mut Option<IMFActivate> = std::ptr::null_mut();
    let mut count = 0u32;
    // SAFETY: MFTEnumEx fills `list` with `count` activation objects it allocated with CoTaskMemAlloc; each is
    // taken out of the array (ownership moves to Rust, released when dropped) and the array freed after.
    unsafe {
        let kind = if hardware {
            MFT_ENUM_FLAG_HARDWARE
        } else {
            MFT_ENUM_FLAG_SYNCMFT
        };
        let flags = kind | MFT_ENUM_FLAG_SORTANDFILTER;
        MFTEnumEx(
            MFT_CATEGORY_VIDEO_ENCODER,
            flags,
            Some(&input),
            Some(&output),
            &mut list,
            &mut count,
        )
        .map_err(|e| error("MFTEnumEx", e))?;
        let activations: Vec<Option<IMFActivate>> =
            (0..count as usize).map(|i| (*list.add(i)).take()).collect();
        CoTaskMemFree(Some(list as *const _));
        for activation in activations.into_iter().flatten() {
            let mut name = [0u16; 256];
            let mut length = 0u32;
            let _ =
                activation.GetString(&MFT_FRIENDLY_NAME_Attribute, &mut name, Some(&mut length));
            if let Ok(transform) = activation.ActivateObject::<IMFTransform>() {
                return Ok((
                    transform,
                    String::from_utf16_lossy(&name[..length as usize]),
                ));
            }
        }
    }
    Err(EncoderError::Unavailable(
        if hardware {
            "no hardware H.264 encoder"
        } else {
            "no H.264 encoder (Media Foundation missing?)"
        }
        .into(),
    ))
}

pub(super) fn media_type(
    subtype: &windows::core::GUID,
    settings: &EncoderSettings,
    h264: bool,
) -> Result<IMFMediaType, EncoderError> {
    // SAFETY: plain attribute setters on a media type this function owns.
    unsafe {
        let t = MFCreateMediaType().map_err(|e| error("MFCreateMediaType", e))?;
        t.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video)
            .map_err(|e| error("major type", e))?;
        t.SetGUID(&MF_MT_SUBTYPE, subtype)
            .map_err(|e| error("subtype", e))?;
        t.SetUINT64(
            &MF_MT_FRAME_SIZE,
            (u64::from(settings.width) << 32) | u64::from(settings.height),
        )
        .map_err(|e| error("frame size", e))?;
        t.SetUINT64(&MF_MT_FRAME_RATE, (u64::from(settings.fps) << 32) | 1)
            .map_err(|e| error("frame rate", e))?;
        t.SetUINT32(&MF_MT_INTERLACE_MODE, MFVideoInterlace_Progressive.0 as u32)
            .map_err(|e| error("interlace", e))?;
        if h264 {
            t.SetUINT32(&MF_MT_AVG_BITRATE, settings.bitrate)
                .map_err(|e| error("bit rate", e))?;
            t.SetUINT32(&MF_MT_MPEG2_PROFILE, eAVEncH264VProfile_Main.0 as u32)
                .map_err(|e| error("profile", e))?;
        }
        Ok(t)
    }
}
