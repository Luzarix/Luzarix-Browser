//! Windows: the screen window ([`window`]) and its Direct3D 11 presenter ([`presenter`]).

mod cursor;
mod host;
mod host_orders;
mod messages;
mod presenter;
mod window;

use windows::Win32::UI::WindowsAndMessaging::{
    DestroyWindow, HWND_TOP, SW_HIDE, SW_SHOWNA, SWP_NOACTIVATE, SetWindowPos, ShowWindow,
};

pub use host::{HostWindow, Layout};
pub use host_orders::HostHandle;
pub use presenter::Presenter;
pub use window::Sink;

/// A screen window inside an application window. Create, place and destroy it on the application window's thread;
/// draw into it from any one thread with a [`Presenter`] made for [`ScreenWindow::hwnd`].
#[derive(Debug)]
pub struct ScreenWindow {
    hwnd: isize,
}

impl ScreenWindow {
    /// Creates the (hidden) window as a child of the window `parent`; its events go to `sink`.
    pub fn create(parent: isize, sink: Sink) -> Result<ScreenWindow, String> {
        let hwnd =
            window::create(window::handle(parent), sink).map_err(|error| error.to_string())?;
        Ok(ScreenWindow {
            hwnd: window::raw(hwnd),
        })
    }

    /// The window's handle, for a [`Presenter`].
    pub fn hwnd(&self) -> isize {
        self.hwnd
    }

    /// Places the window in the parent's client area (physical pixels) and shows it; an empty size hides it.
    pub fn place(&self, x: i32, y: i32, width: u32, height: u32) {
        place_window(self.hwnd, x, y, width, height);
    }

    /// Destroys the window; stop drawing into it first.
    pub fn destroy(self) {
        // SAFETY: our own window, from its parent's thread; its state is freed at WM_NCDESTROY.
        unsafe {
            let _ = DestroyWindow(window::handle(self.hwnd));
        }
    }
}

/// Shows the cursor with this CSS name over the screen window `hwnd`; call on the parent's thread.
pub fn show_cursor(hwnd: isize, name: &str) {
    window::show_cursor(window::handle(hwnd), cursor::load(name));
}

/// Places the screen window `hwnd` (from [`ScreenWindow::hwnd`]) as [`ScreenWindow::place`] does, for an owner that
/// keeps the window elsewhere; call on the parent's thread.
pub fn place_window(hwnd: isize, x: i32, y: i32, width: u32, height: u32) {
    let hwnd = window::handle(hwnd);
    // SAFETY: plain calls on a window handle; a destroyed window makes them fail, nothing more.
    unsafe {
        if width == 0 || height == 0 {
            let _ = ShowWindow(hwnd, SW_HIDE);
            return;
        }
        let _ = SetWindowPos(
            hwnd,
            Some(HWND_TOP),
            x,
            y,
            i32::try_from(width).unwrap_or(i32::MAX),
            i32::try_from(height).unwrap_or(i32::MAX),
            SWP_NOACTIVATE,
        );
        let _ = ShowWindow(hwnd, SW_SHOWNA);
    }
}
