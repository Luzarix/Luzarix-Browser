//! What other threads tell a [`HostWindow`](super::HostWindow): orders in a queue, and a message that wakes its
//! thread to read them.

use std::sync::mpsc::Sender;

use windows::Win32::Foundation::{LPARAM, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_APP};

use super::window::handle;

/// "Read your orders."
pub(super) const WAKE: u32 = WM_APP + 1;

pub(super) enum Order {
    Content(u32, u32),
    Cursor(String),
    Close,
}

/// Orders to a [`HostWindow`] from any thread; they are lost once the window is gone.
#[derive(Debug, Clone)]
pub struct HostHandle {
    pub(super) hwnd: isize,
    pub(super) orders: Sender<Order>,
}

impl HostHandle {
    /// The picture now has this size: the screen window takes its proportions.
    pub fn content(&self, width: u32, height: u32) {
        self.order(Order::Content(width, height));
    }

    /// Shows the cursor with this CSS name over the screen window.
    pub fn cursor(&self, name: &str) {
        self.order(Order::Cursor(name.to_string()));
    }

    /// Ends [`HostWindow::run`].
    pub fn close(&self) {
        self.order(Order::Close);
    }

    fn order(&self, order: Order) {
        if self.orders.send(order).is_ok() {
            // SAFETY: posts a message without pointers; a window that is gone makes it fail.
            let _ = unsafe { PostMessageW(Some(handle(self.hwnd)), WAKE, WPARAM(0), LPARAM(0)) };
        }
    }
}
