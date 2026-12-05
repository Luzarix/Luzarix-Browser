//! The event model of an asynchronous (hardware) encoder MFT: input only after `METransformNeedInput`, output after
//! `METransformHaveOutput`. Events are polled, so a stuck encoder ends in an error, not a hang.

use std::time::{Duration, Instant};

use windows::Win32::Media::MediaFoundation::{
    IMFMediaEventGenerator, IMFTransform, METransformHaveOutput, METransformNeedInput,
    MF_EVENT_FLAG_NO_WAIT,
};

use super::samples::{Output, take_output};
use crate::error::EncoderError;

/// How long an encoder may take to ask for the next frame.
const INPUT_WAIT: Duration = Duration::from_secs(2);
const POLL: Duration = Duration::from_micros(500);

pub(super) struct AsyncPump {
    events: IMFMediaEventGenerator,
    /// Frames the encoder asked for that were not given yet.
    wanted: u32,
}

impl AsyncPump {
    pub(super) fn new(events: IMFMediaEventGenerator) -> AsyncPump {
        AsyncPump { events, wanted: 0 }
    }

    /// Handles the events queued now; access units go to `out`.
    fn poll(
        &mut self,
        transform: &IMFTransform,
        out: &mut Vec<Output>,
    ) -> Result<bool, EncoderError> {
        // SAFETY: a non-blocking event query of the encoder's own generator.
        let Ok(event) = (unsafe { self.events.GetEvent(MF_EVENT_FLAG_NO_WAIT) }) else {
            return Ok(false);
        };
        // SAFETY: the type of an event the generator just gave.
        let kind = unsafe { event.GetType() }
            .map_err(|e| EncoderError::Media(format!("event type: {e}")))?;
        if kind == METransformNeedInput.0 as u32 {
            self.wanted += 1;
        } else if kind == METransformHaveOutput.0 as u32 {
            out.extend(take_output(transform, 0)?);
        }
        Ok(true)
    }

    /// Waits until the encoder takes a frame, collecting its output meanwhile.
    pub(super) fn wait_for_input(
        &mut self,
        transform: &IMFTransform,
        out: &mut Vec<Output>,
    ) -> Result<(), EncoderError> {
        let deadline = Instant::now() + INPUT_WAIT;
        while self.wanted == 0 {
            if !self.poll(transform, out)? {
                if Instant::now() > deadline {
                    return Err(EncoderError::Media(
                        "the hardware encoder stopped asking for frames".into(),
                    ));
                }
                std::thread::sleep(POLL);
            }
        }
        self.wanted -= 1;
        Ok(())
    }

    /// Collects the output that is ready without waiting.
    pub(super) fn collect(
        &mut self,
        transform: &IMFTransform,
        out: &mut Vec<Output>,
    ) -> Result<(), EncoderError> {
        while self.poll(transform, out)? {}
        Ok(())
    }
}
