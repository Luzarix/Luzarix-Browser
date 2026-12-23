//! The screen window: a native child of an application window, above its web view. It receives the mouse and the
//! keyboard directly and reports them through the owner's sink as [`ScreenInput`].

use std::cell::Cell;
use std::ffi::c_void;
use std::sync::Once;

use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM};
use windows::Win32::Graphics::Gdi::ValidateRect;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::{
    CS_DBLCLKS, CreateWindowExW, DLGC_WANTALLKEYS, DefWindowProcW, GWLP_USERDATA, GetClassNameW,
    GetCursorPos, GetWindowLongPtrW, HCURSOR, HMENU, HTCLIENT, IDC_ARROW, LoadCursorW, MA_ACTIVATE,
    RegisterClassExW, SetCursor, SetWindowLongPtrW, WINDOW_EX_STYLE, WM_ERASEBKGND, WM_GETDLGCODE,
    WM_KEYDOWN, WM_KEYUP, WM_MOUSEACTIVATE, WM_MOUSEHWHEEL, WM_MOUSEMOVE, WM_MOUSEWHEEL,
    WM_NCDESTROY, WM_PAINT, WM_SETCURSOR, WM_SYSKEYDOWN, WM_SYSKEYUP, WNDCLASSEXW, WS_CHILD,
    WS_CLIPSIBLINGS, WindowFromPoint,
};
use windows::core::{PCWSTR, Result, w};

use super::messages::{key, modifiers, mouse_button, point, wheel};
use crate::input::{Point, ScreenInput};

const CLASS: PCWSTR = w!("LuzarixBrowserScreen");

/// Where the window's events go; called on the window's thread.
pub type Sink = Box<dyn Fn(ScreenInput)>;

pub(super) struct WindowState {
    pub(super) sink: Sink,
    /// Mouse buttons down now.
    pub(super) held: Cell<u8>,
    /// What the page wants under the pointer; `None` hides it.
    cursor: Cell<Option<HCURSOR>>,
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
            cursor: Cell::new(super::cursor::load("default")),
        });
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, Box::into_raw(state) as isize);
        Ok(hwnd)
    }
}

fn state<'a>(hwnd: HWND) -> Option<&'a WindowState> {
    // SAFETY: GWLP_USERDATA holds the box `create` leaked, freed only at WM_NCDESTROY on this thread.
    unsafe { (GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *const WindowState).as_ref() }
}

/// Changes the cursor of the window, at once when the pointer is over it.
pub(super) fn show_cursor(hwnd: HWND, cursor: Option<HCURSOR>) {
    let Some(state) = is_ours(hwnd).then(|| state(hwnd)).flatten() else {
        return;
    };
    state.cursor.set(cursor);
    let mut at = POINT::default();
    // SAFETY: plain queries of the pointer, then its shape, from the window's thread.
    unsafe {
        if GetCursorPos(&mut at).is_ok() && WindowFromPoint(at) == hwnd {
            SetCursor(cursor);
        }
    }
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
        WM_SETCURSOR if lparam.0 as u32 & 0xffff == HTCLIENT => {
            // SAFETY: a shared system cursor, or none.
            unsafe { SetCursor(state.cursor.get()) };
            LRESULT(1)
        }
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

/// Whether the handle is still a window of this class: a late call may come after its end.
fn is_ours(hwnd: HWND) -> bool {
    let mut name = [0u16; 32];
    // SAFETY: a plain query; it fails for a window that is gone.
    let length = unsafe { GetClassNameW(hwnd, &mut name) };
    // SAFETY: a constant text with its end.
    let class = unsafe { CLASS.as_wide() };
    usize::try_from(length).is_ok_and(|length| name[..length] == *class)
}

/// The raw handle as the owner keeps it.
pub(super) fn raw(hwnd: HWND) -> isize {
    hwnd.0 as isize
}

/// A handle back from its raw value.
pub(super) fn handle(raw: isize) -> HWND {
    HWND(raw as *mut c_void)
}
