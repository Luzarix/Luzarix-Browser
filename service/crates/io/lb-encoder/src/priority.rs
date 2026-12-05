//! The stream thread runs one step above normal priority, as media threads do: a frame that is late by more than
//! its period is a frame lost.

/// Raises the calling thread's priority one step (Windows); nothing elsewhere yet.
pub(crate) fn raise_current_thread() {
    #[cfg(windows)]
    // SAFETY: the pseudo-handle of the calling thread and a documented priority value.
    unsafe {
        use windows::Win32::System::Threading::{
            GetCurrentThread, SetThreadPriority, THREAD_PRIORITY_ABOVE_NORMAL,
        };
        let _ = SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_ABOVE_NORMAL);
    }
}
