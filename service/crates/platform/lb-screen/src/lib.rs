//! Native screen view of Luzarix Browser: a child window inside an application window that draws page frames (BGRA,
//! as a frame ring holds them) with Direct3D 11 — no encoding, no copy through a web view — and reports the mouse and
//! the keyboard in its own pixels ([`ScreenInput`]). The manager's live view uses it, and `HostWindow` gives a program
//! without a window of its own one to put it in; macOS gets its own later.

mod fit;
mod input;
#[cfg(windows)]
mod win;

pub use fit::fit;
pub use input::{Button, Modifiers, NOTCH_PIXELS, Point, ScreenInput, dom_code, wheel_pixels};
#[cfg(windows)]
pub use win::{
    HostHandle, HostWindow, Layout, Presenter, ScreenWindow, Sink, place_window, show_cursor,
};
