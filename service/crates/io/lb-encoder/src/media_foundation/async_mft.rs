//! The event model of an asynchronous (hardware) encoder MFT: input only after `METransformNeedInput`, output after
//! `METransformHaveOutput`, and a drain before it is shut down. Events are polled, so a stuck encoder ends in an
//! error, not a hang.

use std::time::{Duration, Instant};

use windows::Win32::Media::MediaFoundation::{
    IMFMediaEventGenerator, IMFTransform, METransformDrainComplete, METransformHaveOutput,
    METransformNeedInput, MF_EVENT_FLAG_NO_WAIT, MFT_MESSAGE_COMMAND_DRAIN,
};

use super::samples::{Output, take_output};
use crate::error::EncoderError;

/// How long an encoder may take to ask for the next frame.
const INPUT_WAIT: Duration = Duration::from_secs(2);
/// How long an encoder may take to finish the frames it holds before it is shut down.
const DRAIN_WAIT: Duration = Duration::from_secs(2);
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

    /// Handles one queued event, if there is one, and returns its type; access units go to `out`.
    fn next_event(
        &mut self,
        transform: &IMFTransform,
        out: &mut Vec<Output>,
    ) -> Result<Option<u32>, EncoderError> {
        // SAFETY: a non-blocking event query of the encoder's own generator.
        let Ok(event) = (unsafe { self.events.GetEvent(MF_EVENT_FLAG_NO_WAIT) }) else {
            return Ok(None);
        };
        // SAFETY: the type of an event the generator just gave.
        let kind = unsafe { event.GetType() }
            .map_err(|e| EncoderError::Media(format!("event type: {e}")))?;
        if kind == METransformNeedInput.0 as u32 {
            self.wanted += 1;
        } else if kind == METransformHaveOutput.0 as u32 {
            out.extend(take_output(transform, 0)?);
        }
        Ok(Some(kind))
    }

    /// Waits until the encoder takes a frame, collecting its output meanwhile.
    pub(super) fn wait_for_input(
        &mut self,
        transform: &IMFTransform,
        out: &mut Vec<Output>,
    ) -> Result<(), EncoderError> {
        let deadline = Instant::now() + INPUT_WAIT;
        while self.wanted == 0 {
            if self.next_event(transform, out)?.is_none() {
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
        while self.next_event(transform, out)?.is_some() {}
        Ok(())
    }

    /// Lets the encoder finish what it holds (`MFT_MESSAGE_COMMAND_DRAIN` until `METransformDrainComplete`), so no
    /// work of it is left on Media Foundation's work queues when it is shut down: the NVIDIA MFT crashed the
    /// process from such a work item after its release (`nvEncMFTH264x.dll` on an `RTWorkQ` thread, 2026-12-06).
    pub(super) fn drain(&mut self, transform: &IMFTransform) {
        // SAFETY: a command message of our own transform.
        if unsafe { transform.ProcessMessage(MFT_MESSAGE_COMMAND_DRAIN, 0) }.is_err() {
            return;
        }
        let deadline = Instant::now() + DRAIN_WAIT;
        let mut discarded = Vec::new();
        while Instant::now() < deadline {
            match self.next_event(transform, &mut discarded) {
                Ok(Some(kind)) if kind == METransformDrainComplete.0 as u32 => return,
                Ok(Some(_)) => discarded.clear(),
                Ok(None) => std::thread::sleep(POLL),
                Err(_) => return,
            }
        }
    }
}
