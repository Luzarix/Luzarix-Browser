//! The end of the user's session (sign-out, restart, shutdown of the computer): Windows tells it only to programs with
//! a window and simply ends the others. A hidden window hears it, and the program finishes its work before it answers.
//!
//! On macOS the end of the session is a signal; that part comes with the macOS work.

use std::io;

/// Listens until the program ends. When the session ends, `finish` runs and Windows waits for it; when it takes longer
/// than a few seconds, Windows shows `reason` and lets the user go on without waiting.
pub fn listen(reason: &str, finish: impl Fn() + Send + 'static) -> io::Result<Listener> {
    sys::listen(reason, Box::new(finish))
}

/// The listening window.
#[derive(Debug, Clone, Copy)]
pub struct Listener {
    /// Its handle.
    pub window: isize,
}

#[cfg(not(windows))]
mod sys {
    use std::io;

    pub(super) fn listen(
        _reason: &str,
        _finish: Box<dyn Fn() + Send>,
    ) -> io::Result<super::Listener> {
        Ok(super::Listener { window: 0 })
    }
}

#[cfg(windows)]
mod sys {
    use std::cell::RefCell;
    use std::sync::mpsc;
    use std::{io, ptr};

    use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
    use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows_sys::Win32::System::Shutdown::{
        ShutdownBlockReasonCreate, ShutdownBlockReasonDestroy,
    };
    use windows_sys::Win32::System::Threading::SetProcessShutdownParameters;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DefWindowProcW, DispatchMessageW, GetMessageW, MSG, RegisterClassW,
        WM_ENDSESSION, WM_QUERYENDSESSION, WNDCLASSW,
    };

    use crate::win::wide::wide;

    /// Told before the programs of the usual level (0x280): engines still run when this one stops them.
    const FIRST: u32 = 0x3FF;
    const CLASS: &str = "LuzarixBrowserSessionEnd";

    struct Work {
        reason: Vec<u16>,
        finish: Box<dyn Fn() + Send>,
    }

    thread_local! {
        /// The work of this thread's window.
        static WORK: RefCell<Option<Work>> = const { RefCell::new(None) };
    }

    pub(super) fn listen(
        reason: &str,
        finish: Box<dyn Fn() + Send>,
    ) -> io::Result<super::Listener> {
        let work = Work {
            reason: wide(reason),
            finish,
        };
        let (sender, created) = mpsc::channel();
        std::thread::Builder::new()
            .name("session end".into())
            .spawn(move || {
                WORK.set(Some(work));
                let window = create();
                let listening = window.is_ok();
                let _ = sender.send(window);
                if listening {
                    pump();
                }
            })?;
        let window = created
            .recv()
            .map_err(|_| io::Error::other("the thread of the window ended"))??;
        // SAFETY: a call without pointers.
        unsafe { SetProcessShutdownParameters(FIRST, 0) };
        Ok(super::Listener { window })
    }

    /// A top-level window that is never shown (a message-only window is not told about the session).
    fn create() -> io::Result<isize> {
        let class = wide(CLASS);
        // SAFETY: the class and its name outlive the calls; the procedure is a function of this module.
        let window = unsafe {
            let instance = GetModuleHandleW(ptr::null());
            let mut description: WNDCLASSW = std::mem::zeroed();
            description.lpfnWndProc = Some(procedure);
            description.hInstance = instance;
            description.lpszClassName = class.as_ptr();
            // Registered already by an earlier listener of the process: the same class.
            RegisterClassW(&description);
            CreateWindowExW(
                0,
                class.as_ptr(),
                class.as_ptr(),
                0,
                0,
                0,
                0,
                0,
                ptr::null_mut(),
                ptr::null_mut(),
                instance,
                ptr::null(),
            )
        };
        if window.is_null() {
            return Err(io::Error::last_os_error());
        }
        Ok(window as isize)
    }

    fn pump() {
        // SAFETY: an all-zero MSG is a valid output buffer, used only by these calls.
        unsafe {
            let mut message: MSG = std::mem::zeroed();
            while GetMessageW(&mut message, ptr::null_mut(), 0, 0) > 0 {
                DispatchMessageW(&message);
            }
        }
    }

    unsafe extern "system" fn procedure(
        window: HWND,
        message: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        match message {
            WM_QUERYENDSESSION => {
                WORK.with_borrow(|work| {
                    if let Some(work) = work {
                        // SAFETY: the window of this thread and a null-terminated text.
                        unsafe { ShutdownBlockReasonCreate(window, work.reason.as_ptr()) };
                    }
                });
                1
            }
            WM_ENDSESSION => {
                if wparam != 0 {
                    WORK.with_borrow(|work| work.as_ref().map(|work| (work.finish)()));
                }
                // SAFETY: the window of this thread.
                unsafe { ShutdownBlockReasonDestroy(window) };
                0
            }
            // SAFETY: the arguments are passed on as they came.
            _ => unsafe { DefWindowProcW(window, message, wparam, lparam) },
        }
    }
}

#[cfg(all(test, windows))]
mod tests {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};

    use windows_sys::Win32::Foundation::HWND;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        SendMessageW, WM_ENDSESSION, WM_QUERYENDSESSION,
    };

    #[test]
    fn the_work_is_finished_before_windows_gets_its_answer() {
        let finished = Arc::new(AtomicUsize::new(0));
        let counter = finished.clone();
        let listener = super::listen("Saving", move || {
            std::thread::sleep(std::time::Duration::from_millis(100));
            counter.fetch_add(1, Ordering::SeqCst);
        })
        .expect("a window");
        // SAFETY: the window belongs to this process; the messages carry no pointers.
        let send =
            |message, ends| unsafe { SendMessageW(listener.window as HWND, message, ends, 0) };
        assert_eq!(send(WM_QUERYENDSESSION, 0), 1, "the session may end");
        send(WM_ENDSESSION, 0);
        assert_eq!(finished.load(Ordering::SeqCst), 0, "it goes on after all");
        send(WM_QUERYENDSESSION, 0);
        send(WM_ENDSESSION, 1);
        assert_eq!(finished.load(Ordering::SeqCst), 1);
    }
}
