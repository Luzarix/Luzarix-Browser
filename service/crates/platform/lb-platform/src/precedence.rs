//! The place of this process among the programs that want a processor.
//!
//! The network of every profile runs through one process of ours. The network of an ordinary browser runs in the system's
//! kernel, before every program. On a computer without a free processor ours would wait for its turn, up to 180 ms on
//! Windows Server: long enough for Chrome's DNS client to give a name up, and with it the name's HTTPS records.

use std::io;

/// Lets this process go before ordinary programs. Programs it starts stay ordinary, and a process that somebody started
/// below the ordinary place stays there. On macOS only an administrator may ask for this, so nothing changes there.
pub fn go_before_ordinary_programs() -> io::Result<()> {
    sys::go_before_ordinary_programs()
}

#[cfg(not(windows))]
mod sys {
    pub(super) fn go_before_ordinary_programs() -> std::io::Result<()> {
        Ok(())
    }
}

#[cfg(windows)]
mod sys {
    use std::io;

    use windows_sys::Win32::System::Threading::{
        ABOVE_NORMAL_PRIORITY_CLASS, GetCurrentProcess, GetPriorityClass, NORMAL_PRIORITY_CLASS,
        SetPriorityClass,
    };

    pub(super) fn go_before_ordinary_programs() -> io::Result<()> {
        // SAFETY: the handle of the current process is always valid and needs no closing.
        let done = unsafe {
            let this = GetCurrentProcess();
            GetPriorityClass(this) != NORMAL_PRIORITY_CLASS
                || SetPriorityClass(this, ABOVE_NORMAL_PRIORITY_CLASS) != 0
        };
        if done {
            Ok(())
        } else {
            Err(io::Error::last_os_error())
        }
    }
}
