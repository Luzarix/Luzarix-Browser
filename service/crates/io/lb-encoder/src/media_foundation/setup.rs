//! Setting an encoder up: a hardware one unlocked for asynchronous use with a Direct3D device, or the software one;
//! low latency, constant bit rate, no B-frames, then streaming started.

use windows::Win32::Media::MediaFoundation::{
    CODECAPI_AVEncCommonMeanBitRate, CODECAPI_AVEncCommonRateControlMode,
    CODECAPI_AVEncMPVDefaultBPictureCount, CODECAPI_AVEncMPVGOPSize, CODECAPI_AVLowLatencyMode,
    ICodecAPI, IMFDXGIDeviceManager, IMFMediaEventGenerator, IMFTransform, MF_LOW_LATENCY,
    MF_TRANSFORM_ASYNC_UNLOCK, MFT_MESSAGE_NOTIFY_BEGIN_STREAMING,
    MFT_MESSAGE_NOTIFY_START_OF_STREAM, MFT_MESSAGE_SET_D3D_MANAGER, MFVideoFormat_H264,
    MFVideoFormat_NV12, eAVEncCommonRateControlMode_CBR,
};
use windows::core::Interface;

use super::async_mft::AsyncPump;
use super::d3d;
use super::mft::{error, find_encoder, media_type, variant_bool, variant_u32};
use crate::encoder::EncoderSettings;
use crate::error::EncoderError;

/// Types, rate control and streaming start of an encoder; returns its CODECAPI.
fn configure(
    transform: &IMFTransform,
    settings: &EncoderSettings,
) -> Result<Option<ICodecAPI>, EncoderError> {
    // SAFETY: the transform is ours; low latency is an attribute set before the types, and the types are set output
    // first, as H.264 encoders require.
    unsafe {
        if let Ok(attributes) = transform.GetAttributes() {
            let _ = attributes.SetUINT32(&MF_LOW_LATENCY, 1);
        }
        transform
            .SetOutputType(0, &media_type(&MFVideoFormat_H264, settings, true)?, 0)
            .map_err(|e| error("SetOutputType", e))?;
        transform
            .SetInputType(0, &media_type(&MFVideoFormat_NV12, settings, false)?, 0)
            .map_err(|e| error("SetInputType", e))?;
    }
    let codec = transform.cast::<ICodecAPI>().ok();
    if let Some(codec) = &codec {
        let cbr = eAVEncCommonRateControlMode_CBR.0 as u32;
        // SAFETY: CODECAPI properties of the encoder, set before streaming; an encoder may refuse some.
        unsafe {
            let _ = codec.SetValue(&CODECAPI_AVLowLatencyMode, &variant_bool(true));
            let _ = codec.SetValue(&CODECAPI_AVEncCommonRateControlMode, &variant_u32(cbr));
            let _ = codec.SetValue(
                &CODECAPI_AVEncCommonMeanBitRate,
                &variant_u32(settings.bitrate),
            );
            let _ = codec.SetValue(&CODECAPI_AVEncMPVGOPSize, &variant_u32(settings.gop));
            // No B-frames: every frame leaves the encoder before the next one comes.
            let _ = codec.SetValue(&CODECAPI_AVEncMPVDefaultBPictureCount, &variant_u32(0));
        }
    }
    // SAFETY: the start messages of our transform, its types set.
    unsafe {
        transform
            .ProcessMessage(MFT_MESSAGE_NOTIFY_BEGIN_STREAMING, 0)
            .map_err(|e| error("begin", e))?;
        transform
            .ProcessMessage(MFT_MESSAGE_NOTIFY_START_OF_STREAM, 0)
            .map_err(|e| error("start", e))?;
    }
    Ok(codec)
}

/// What `open` builds.
pub(super) struct Parts {
    pub(super) transform: IMFTransform,
    pub(super) name: String,
    pub(super) pump: Option<AsyncPump>,
    pub(super) codec: Option<ICodecAPI>,
    pub(super) devices: Option<IMFDXGIDeviceManager>,
}

/// A hardware encoder unlocked for asynchronous use, given a Direct3D device when one can be made, configured, with
/// its event pump.
pub(super) fn hardware(settings: &EncoderSettings) -> Result<Parts, EncoderError> {
    let (transform, name) = find_encoder(true)?;
    // SAFETY: an asynchronous MFT is unlocked through its own attributes before any other call.
    unsafe {
        let attributes = transform
            .GetAttributes()
            .map_err(|e| error("GetAttributes", e))?;
        attributes
            .SetUINT32(&MF_TRANSFORM_ASYNC_UNLOCK, 1)
            .map_err(|e| error("unlock", e))?;
    }
    let devices = d3d::device_manager().ok();
    if let Some(devices) = &devices {
        // SAFETY: the manager outlives the transform: the encoder releases it last. Without it the MFT encodes from
        // system memory.
        let _ = unsafe {
            transform.ProcessMessage(MFT_MESSAGE_SET_D3D_MANAGER, devices.as_raw() as usize)
        };
    }
    let events = transform
        .cast::<IMFMediaEventGenerator>()
        .map_err(|e| error("events", e))?;
    let codec = configure(&transform, settings)?;
    Ok(Parts {
        transform,
        name,
        pump: Some(AsyncPump::new(events)),
        codec,
        devices,
    })
}

/// The software encoder, configured.
pub(super) fn software(settings: &EncoderSettings) -> Result<Parts, EncoderError> {
    let (transform, name) = find_encoder(false)?;
    let codec = configure(&transform, settings)?;
    Ok(Parts {
        transform,
        name,
        pump: None,
        codec,
        devices: None,
    })
}
