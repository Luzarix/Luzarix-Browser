//! The screen window: a native child of an application window, above its web view. It receives the mouse and the
//! keyboard directly and reports them through the owner's sink as [`ScreenInput`].

use std::cell::Cell;
use std::ffi::c_void;
use std::sync::Once;

use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM};
use windows::Win32::Graphics::Gdi::{ScreenToClient, ValidateRect};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetKeyState, ReleaseCapture, SetCapture, SetFocus, VK_CONTROL, VK_F4, VK_LWIN, VK_MENU,
    VK_RWIN, VK_SHIFT,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CS_DBLCLKS, CreateWindowExW, DLGC_WANTALLKEYS, DefWindowProcW, GWLP_USERDATA,
    GetWindowLongPtrW, HMENU, IDC_ARROW, LoadCursorW, MA_ACTIVATE, RegisterClassExW,
    SetWindowLongPtrW, WINDOW_EX_STYLE, WM_ERASEBKGND, WM_GETDLGCODE, WM_KEYDOWN, WM_KEYUP,
    WM_LBUTTONDBLCLK, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MBUTTONDBLCLK, WM_MBUTTONDOWN, WM_MBUTTONUP,
    WM_MOUSEACTIVATE, WM_MOUSEHWHEEL, WM_MOUSEMOVE, WM_MOUSEWHEEL, WM_NCDESTROY, WM_PAINT,
    WM_RBUTTONDBLCLK, WM_RBUTTONDOWN, WM_RBUTTONUP, WM_SYSKEYDOWN, WM_SYSKEYUP, WNDCLASSEXW,
    WS_CHILD, WS_CLIPSIBLINGS,
};
use windows::core::{PCWSTR, Result, w};

use crate::input::{Button, Modifiers, Point, ScreenInput, dom_code, wheel_pixels};

const CLASS: PCWSTR = w!("LuzarixBrowserScreen");

/// Where the window's events go; called on the window's thread.
pub type Sink = Box<dyn Fn(ScreenInput)>;

struct WindowState {
    sink: Sink,
    held: Cell<u8>,
}

/// Creates the (hidden) screen window as a child of `parent`. Call on the parent's thread.
pub(super) fn create(parent: HWND, sink: Sink) -> Result<HWND> {
    static REGISTER: Once = Once::new();
    // SAFETY: plain Win32 calls; the class name and the procedure live for the whole process.
    unsafe {
        let instance = GetModuleHandleW(None)?;
        REGISTER.call_once(|| {
            let class = WNDCLASSEXW {
                cbSize: size_of::<WNDCLASSEXW>() as u32,
                style: CS_DBLCLKS,
                lpfnWndProc: Some(procedure),
                hInstance: instance.into(),
                hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
                lpszClassName: CLASS,
                ..Default::default()
            };
            RegisterClassExW(&class);
        });
        let hwnd = CreateWindowExW(
            WINDOW_EX_STYLE(0),
            CLASS,
            w!(""),
            WS_CHILD | WS_CLIPSIBLINGS,
            0,
            0,
            1,
            1,
            Some(parent),
            Some(HMENU::default()),
            Some(instance.into()),
            None,
        )?;
        let state = Box::new(WindowState {
            sink,
            held: Cell::new(0),
        });
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, Box::into_raw(state) as isize);
        Ok(hwnd)
    }
}

fn state<'a>(hwnd: HWND) -> Option<&'a WindowState> {
    // SAFETY: GWLP_USERDATA holds the box `create` leaked, freed only at WM_NCDESTROY on this thread.
    unsafe { (GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *const WindowState).as_ref() }
}

fn point(lparam: LPARAM) -> (i32, i32) {
    let value = lparam.0 as u32;
    (
        i32::from((value & 0xffff) as u16 as i16),
        i32::from((value >> 16) as u16 as i16),
    )
}

fn modifiers() -> Modifiers {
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

fn mouse_button(hwnd: HWND, state: &WindowState, message: u32, lparam: LPARAM) -> bool {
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

fn wheel(hwnd: HWND, state: &WindowState, horizontal: bool, wparam: WPARAM, lparam: LPARAM) {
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
fn key(state: &WindowState, down: bool, wparam: WPARAM, lparam: LPARAM) -> bool {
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

extern "system" fn procedure(hwnd: HWND, message: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    let Some(state) = state(hwnd) else {
        // SAFETY: default handling of a message of our window.
        return unsafe { DefWindowProcW(hwnd, message, wparam, lparam) };
    };
    match message {
        WM_MOUSEMOVE => {
            let (x, y) = point(lparam);
            (state.sink)(ScreenInput::Move(Point { x, y }, modifiers()));
            LRESULT(0)
        }
        _ if mouse_button(hwnd, state, message, lparam) => LRESULT(0),
        WM_MOUSEWHEEL | WM_MOUSEHWHEEL => {
            wheel(hwnd, state, message == WM_MOUSEHWHEEL, wparam, lparam);
            LRESULT(0)
        }
        WM_KEYDOWN | WM_SYSKEYDOWN if key(state, true, wparam, lparam) => LRESULT(0),
        WM_KEYUP | WM_SYSKEYUP if key(state, false, wparam, lparam) => LRESULT(0),
        WM_GETDLGCODE => LRESULT(DLGC_WANTALLKEYS as isize),
        WM_MOUSEACTIVATE => LRESULT(MA_ACTIVATE as isize),
        WM_ERASEBKGND => LRESULT(1),
        // SAFETY: marks our own window painted (the presenter draws it).
        WM_PAINT => unsafe {
            let _ = ValidateRect(Some(hwnd), None);
            LRESULT(0)
        },
        // SAFETY: frees the state `create` leaked, once, on the window's own thread.
        WM_NCDESTROY => unsafe {
            let raw = SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0) as *mut WindowState;
            if !raw.is_null() {
                drop(Box::from_raw(raw));
            }
            DefWindowProcW(hwnd, message, wparam, lparam)
        },
        // SAFETY: default handling of a message of our window.
        _ => unsafe { DefWindowProcW(hwnd, message, wparam, lparam) },
    }
}

/// The raw handle as the owner keeps it.
pub(super) fn raw(hwnd: HWND) -> isize {
    hwnd.0 as isize
}

/// A handle back from its raw value.
pub(super) fn handle(raw: isize) -> HWND {
    HWND(raw as *mut c_void)
}
