//! H.264 with Media Foundation (the emulator's `luz-platform::media::h264`): an encoder MFT fed NV12 frames, giving
//! Annex-B access units with the parameter sets before every key frame. A hardware encoder (asynchronous) when there
//! is one that takes the settings, else the software one. Low latency, constant bit rate, a key frame on request and
//! every `gop` frames.

mod async_mft;
mod d3d;
mod library;
mod mft;
mod samples;
mod setup;

use std::mem::ManuallyDrop;
use std::sync::{Mutex, OnceLock, PoisonError};
use std::time::Duration;
use windows::Win32::Media::MediaFoundation::{
    CODECAPI_AVEncVideoForceKeyFrame, ICodecAPI, IMFDXGIDeviceManager, IMFShutdown, IMFTransform,
    MF_VERSION, MFSTARTUP_LITE, MFT_MESSAGE_COMMAND_FLUSH, MFT_MESSAGE_NOTIFY_END_OF_STREAM,
    MFT_MESSAGE_NOTIFY_END_STREAMING, MFT_OUTPUT_STREAM_PROVIDES_SAMPLES,
};

use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx};
use windows::core::Interface;

use crate::annexb;
use crate::encoder::{EncodedUnit, EncoderSettings};
use crate::error::EncoderError;
use async_mft::AsyncPump;
use library::library;
use mft::{error, variant_u32};
use samples::{sample, take_output};
use setup::{Parts, hardware, software};

/// Encoders are opened and released one at a time in the process.
static LIFECYCLE: Mutex<()> = Mutex::new(());
/// How long a hardware encoder's own work items may still run after `Shutdown`. The NVIDIA MFT
/// (`nvEncMFTH264x.dll`) finishes them on Media Foundation's work queue threads; releasing it earlier crashed the
/// process (0xC0000005 in `ntdll` on an `RTWorkQ` thread: 1–9 of 10 runs without this pause, 0 of 30 with 300 ms,
/// 2026-12-06).
const RELEASE_GRACE: Duration = Duration::from_millis(500);

/// An open Media Foundation encoder.
pub(crate) struct Encoder {
    // The COM objects are released by hand in `drop`, while the lifecycle lock is held.
    transform: ManuallyDrop<IMFTransform>,
    codec: ManuallyDrop<Option<ICodecAPI>>,
    /// The event pump of an asynchronous (hardware) encoder.
    pump: ManuallyDrop<Option<AsyncPump>>,
    /// The Direct3D device of a hardware encoder; released after the transform.
    devices: ManuallyDrop<Option<IMFDXGIDeviceManager>>,
    /// Output buffer to give a synchronous encoder that does not provide samples; 0 when it does.
    output_size: u32,
    /// One frame in 100 ns units.
    frame_duration: i64,
    name: String,
    hardware: bool,
}

impl Encoder {
    pub(crate) fn open(
        settings: EncoderSettings,
        software_only: bool,
    ) -> Result<Encoder, EncoderError> {
        let _turn = LIFECYCLE.lock().unwrap_or_else(PoisonError::into_inner);
        // SAFETY: COM starts once per thread (repeated calls are counted).
        let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
        start_media_foundation()?;
        let found = if software_only {
            None
        } else {
            hardware(&settings).ok()
        };
        let parts = match found {
            Some(parts) => parts,
            None => software(&settings)?,
        };
        let Parts {
            transform,
            name,
            pump,
            codec,
            devices,
        } = parts;
        // SAFETY: stream info of our configured transform.
        let stream = unsafe { transform.GetOutputStreamInfo(0) }
            .map_err(|e| error("GetOutputStreamInfo", e))?;
        let provides = stream.dwFlags & MFT_OUTPUT_STREAM_PROVIDES_SAMPLES.0 as u32 != 0;
        Ok(Encoder {
            transform: ManuallyDrop::new(transform),
            codec: ManuallyDrop::new(codec),
            hardware: pump.is_some(),
            pump: ManuallyDrop::new(pump),
            devices: ManuallyDrop::new(devices),
            output_size: if provides {
                0
            } else {
                stream.cbSize.max(settings.width * settings.height)
            },
            frame_duration: 10_000_000 / i64::from(settings.fps.max(1)),
            name,
        })
    }

    pub(crate) fn name(&self) -> &str {
        &self.name
    }

    pub(crate) fn hardware(&self) -> bool {
        self.hardware
    }

    pub(crate) fn encode(
        &mut self,
        nv12: &[u8],
        time_us: u64,
        key: bool,
    ) -> Result<Vec<EncodedUnit>, EncoderError> {
        let mut outputs = Vec::new();
        if let Some(pump) = &mut *self.pump {
            pump.wait_for_input(&self.transform, &mut outputs)?;
        }
        if key && let Some(codec) = &*self.codec {
            // SAFETY: a CODECAPI property of our encoder.
            let _ = unsafe { codec.SetValue(&CODECAPI_AVEncVideoForceKeyFrame, &variant_u32(1)) };
        }
        let time = i64::try_from(time_us).unwrap_or(i64::MAX / 10) * 10;
        let input = sample(nv12, time, self.frame_duration)?;
        // SAFETY: the sample is ours and stays alive for the call.
        unsafe { self.transform.ProcessInput(0, &input, 0) }
            .map_err(|e| error("ProcessInput", e))?;
        match &mut *self.pump {
            Some(pump) => pump.collect(&self.transform, &mut outputs)?,
            None => {
                while let Some(output) = take_output(&self.transform, self.output_size)? {
                    outputs.push(output);
                }
            }
        }
        Ok(outputs
            .into_iter()
            .map(|(data, time)| EncodedUnit {
                key: annexb::is_key(&data),
                time_us: u64::try_from(time / 10).unwrap_or(0),
                data,
            })
            .collect())
    }
}

/// Starts Media Foundation once for the process. It is never shut down: no work queue of an encoder may outlive it.
fn start_media_foundation() -> Result<(), EncoderError> {
    static STARTED: OnceLock<Result<(), String>> = OnceLock::new();
    let startup = library()?.startup;
    let started = STARTED.get_or_init(|| {
        // SAFETY: the process-wide start of Media Foundation, done once.
        unsafe { startup(MF_VERSION, MFSTARTUP_LITE) }
            .ok()
            .map_err(|e| e.to_string())
    });
    started
        .clone()
        .map_err(|e| EncoderError::Media(format!("MFStartup: {e}")))
}

impl Drop for Encoder {
    fn drop(&mut self) {
        let _turn = LIFECYCLE.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(pump) = &mut *self.pump {
            pump.drain(&self.transform);
        }
        // SAFETY: the flush, end messages and shutdown of our own transform, not used after this. An asynchronous
        // MFT must be drained and shut down before its release, or its work items may still call into it.
        unsafe {
            let _ = self.transform.ProcessMessage(MFT_MESSAGE_COMMAND_FLUSH, 0);
            let _ = self
                .transform
                .ProcessMessage(MFT_MESSAGE_NOTIFY_END_OF_STREAM, 0);
            let _ = self
                .transform
                .ProcessMessage(MFT_MESSAGE_NOTIFY_END_STREAMING, 0);
            if let Ok(shutdown) = self.transform.cast::<IMFShutdown>() {
                let _ = shutdown.Shutdown();
            }
            if self.hardware {
                std::thread::sleep(RELEASE_GRACE);
            }
            // Each field is dropped exactly once, here, and never used after.
            ManuallyDrop::drop(&mut self.pump);
            ManuallyDrop::drop(&mut self.codec);
            ManuallyDrop::drop(&mut self.transform);
            ManuallyDrop::drop(&mut self.devices);
        }
    }
}
