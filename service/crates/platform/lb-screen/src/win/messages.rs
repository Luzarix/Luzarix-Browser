//! The mouse and keyboard messages of the screen window as [`ScreenInput`].

use windows::Win32::Foundation::{HWND, LPARAM, POINT, WPARAM};
use windows::Win32::Graphics::Gdi::ScreenToClient;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetKeyState, ReleaseCapture, SetCapture, SetFocus, VK_CONTROL, VK_F4, VK_LWIN, VK_MENU,
    VK_RWIN, VK_SHIFT,
};
use windows::Win32::UI::WindowsAndMessaging::{
    WM_LBUTTONDBLCLK, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MBUTTONDBLCLK, WM_MBUTTONDOWN, WM_MBUTTONUP,
    WM_RBUTTONDBLCLK, WM_RBUTTONDOWN, WM_RBUTTONUP,
};

use super::window::WindowState;
use crate::input::{Button, Modifiers, Point, ScreenInput, dom_code, wheel_pixels};

/// The position a mouse message carries.
pub(super) fn point(lparam: LPARAM) -> (i32, i32) {
    let value = lparam.0 as u32;
    (
        i32::from((value & 0xffff) as u16 as i16),
        i32::from((value >> 16) as u16 as i16),
    )
}

/// The modifier keys held now.
pub(super) fn modifiers() -> Modifiers {
    // SAFETY: plain queries of this thread's keyboard state.
    let down = |key: u16| unsafe { GetKeyState(i32::from(key)) } < 0;
    Modifiers {
        shift: down(VK_SHIFT.0),
        control: down(VK_CONTROL.0),
        alt: down(VK_MENU.0),
        meta: down(VK_LWIN.0) || down(VK_RWIN.0),
    }
}

fn button(message: u32) -> Option<(Button, bool, u8)> {
    Some(match message {
        WM_LBUTTONDOWN => (Button::Left, true, 1),
        WM_LBUTTONDBLCLK => (Button::Left, true, 2),
        WM_LBUTTONUP => (Button::Left, false, 1),
        WM_MBUTTONDOWN => (Button::Middle, true, 1),
        WM_MBUTTONDBLCLK => (Button::Middle, true, 2),
        WM_MBUTTONUP => (Button::Middle, false, 1),
        WM_RBUTTONDOWN => (Button::Right, true, 1),
        WM_RBUTTONDBLCLK => (Button::Right, true, 2),
        WM_RBUTTONUP => (Button::Right, false, 1),
        _ => return None,
    })
}

/// Reports a mouse button; `false` when `message` is about something else.
pub(super) fn mouse_button(hwnd: HWND, state: &WindowState, message: u32, lparam: LPARAM) -> bool {
    let Some((which, down, clicks)) = button(message) else {
        return false;
    };
    let (x, y) = point(lparam);
    let modifiers = modifiers();
    // SAFETY (each call): Win32 calls on our own window from its thread.
    if down {
        if state.held.replace(state.held.get() + 1) == 0 {
            unsafe { SetCapture(hwnd) };
        }
        let _ = unsafe { SetFocus(Some(hwnd)) };
        (state.sink)(ScreenInput::Down(Point { x, y }, which, clicks, modifiers));
    } else {
        if state.held.replace(state.held.get().saturating_sub(1)) <= 1 {
            let _ = unsafe { ReleaseCapture() };
        }
        (state.sink)(ScreenInput::Up(Point { x, y }, which, modifiers));
    }
    true
}

/// Reports the wheel.
pub(super) fn wheel(
    hwnd: HWND,
    state: &WindowState,
    horizontal: bool,
    wparam: WPARAM,
    lparam: LPARAM,
) {
    let raw = (wparam.0 >> 16) as u16 as i16;
    let (sx, sy) = point(lparam);
    let mut at = POINT { x: sx, y: sy };
    // SAFETY: converts a point of the screen into our window's client area.
    let _ = unsafe { ScreenToClient(hwnd, &mut at) };
    let pixels = wheel_pixels(raw);
    let (delta_x, delta_y) = if horizontal {
        (-pixels, 0.0)
    } else {
        (0.0, pixels)
    };
    (state.sink)(ScreenInput::Wheel(
        Point { x: at.x, y: at.y },
        delta_x,
        delta_y,
        modifiers(),
    ));
}

/// Reports a key; Alt+F4 still closes the application window.
pub(super) fn key(state: &WindowState, down: bool, wparam: WPARAM, lparam: LPARAM) -> bool {
    let modifiers = modifiers();
    if modifiers.alt && wparam.0 == usize::from(VK_F4.0) {
        return false;
    }
    let scan = (lparam.0 as u32 >> 16) & 0xff;
    let extended = (lparam.0 as u32 >> 24) & 1 == 1;
    if let Some(code) = dom_code(scan, extended) {
        (state.sink)(ScreenInput::Key(down, code, modifiers));
    }
    true
}
