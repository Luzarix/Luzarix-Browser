//! A plain top-level window around one screen window, for a program that has no window of its own (an example, a
//! small tool). It keeps the picture's proportions, gives the screen window the keyboard, and takes orders from other
//! threads. An application with its own windows uses [`ScreenWindow`](super::ScreenWindow) alone.

use std::cell::Cell;
use std::sync::mpsc::{Receiver, channel};

use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{BLACK_BRUSH, GetStockObject, HBRUSH};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::HiDpi::{
    DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetThreadDpiAwarenessContext,
};
use windows::Win32::UI::Input::KeyboardAndMouse::SetFocus;
use windows::Win32::UI::WindowsAndMessaging::{
    AdjustWindowRectEx, CW_USEDEFAULT, CreateWindowExW, DefWindowProcW, DestroyWindow,
    DispatchMessageW, GWLP_USERDATA, GetClientRect, GetMessageW, GetWindowLongPtrW, IDC_ARROW,
    LoadCursorW, MSG, PostQuitMessage, RegisterClassExW, SW_HIDE, SW_SHOWNORMAL, SetWindowLongPtrW,
    ShowWindow, TranslateMessage, WINDOW_EX_STYLE, WM_CLOSE, WM_NCDESTROY, WM_SETFOCUS, WM_SIZE,
    WNDCLASSEXW, WS_CLIPCHILDREN, WS_OVERLAPPEDWINDOW,
};
use windows::core::{HSTRING, PCWSTR, Result, w};

use super::host_orders::{HostHandle, Order, WAKE};
use super::window::{handle, raw};
use crate::fit::fit;

const CLASS: PCWSTR = w!("LuzarixBrowserScreenHost");

/// Told the size of the screen window after every layout, on the window's thread.
pub type Layout = Box<dyn Fn(u32, u32)>;

struct HostState {
    orders: Receiver<Order>,
    screen: Cell<isize>,
    content: Cell<(u32, u32)>,
    layout: Cell<Option<Layout>>,
}

/// The top-level window; dropping it destroys it and its screen window.
#[derive(Debug)]
pub struct HostWindow {
    handle: HostHandle,
}

impl HostWindow {
    /// Creates the (hidden) window with a client area of about `width` × `height` physical pixels; the thread becomes
    /// DPI aware per monitor.
    pub fn create(title: &str, width: u32, height: u32) -> std::result::Result<HostWindow, String> {
        let (orders, queue) = channel();
        let hwnd = create(title, width, height).map_err(|error| error.to_string())?;
        let state = Box::new(HostState {
            orders: queue,
            screen: Cell::new(0),
            content: Cell::new((0, 0)),
            layout: Cell::new(None),
        });
        // SAFETY: our own window; the box is freed at WM_NCDESTROY.
        unsafe { SetWindowLongPtrW(hwnd, GWLP_USERDATA, Box::into_raw(state) as isize) };
        let handle = HostHandle {
            hwnd: raw(hwnd),
            orders,
        };
        Ok(HostWindow { handle })
    }

    /// The window's handle: the parent for [`ScreenWindow::create`](super::ScreenWindow::create).
    pub fn hwnd(&self) -> isize {
        self.handle.hwnd
    }

    /// Orders for this window.
    pub fn handle(&self) -> HostHandle {
        self.handle.clone()
    }

    /// Lays `screen` (a screen window made in this one) out in the client area from now on.
    pub fn attach(&self, screen: isize, layout: Layout) {
        if let Some(state) = state(handle(self.handle.hwnd)) {
            state.screen.set(screen);
            state.layout.set(Some(layout));
        }
    }

    /// Shows the window and handles its thread's messages until it is closed. The window is then hidden, not yet
    /// destroyed: stop drawing into the screen window before dropping this.
    pub fn run(&self) {
        let hwnd = handle(self.handle.hwnd);
        let mut message = MSG::default();
        // SAFETY: the message loop of the window's own thread; `message` outlives the calls.
        unsafe {
            let _ = ShowWindow(hwnd, SW_SHOWNORMAL);
            while GetMessageW(&mut message, None, 0, 0).0 > 0 {
                let _ = TranslateMessage(&message);
                DispatchMessageW(&message);
            }
        }
    }
}

impl Drop for HostWindow {
    fn drop(&mut self) {
        // SAFETY: our own window, from its thread.
        let _ = unsafe { DestroyWindow(handle(self.handle.hwnd)) };
    }
}

fn create(title: &str, width: u32, height: u32) -> Result<HWND> {
    // SAFETY: plain Win32 calls; the class name and the procedure live for the whole process.
    unsafe {
        SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let instance = GetModuleHandleW(None)?;
        let class = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(procedure),
            hInstance: instance.into(),
            hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
            hbrBackground: HBRUSH(GetStockObject(BLACK_BRUSH).0),
            lpszClassName: CLASS,
            ..Default::default()
        };
        // A second window finds the class registered already.
        RegisterClassExW(&class);
        let style = WS_OVERLAPPEDWINDOW | WS_CLIPCHILDREN;
        let mut outer = RECT {
            right: i32::try_from(width).unwrap_or(i32::MAX),
            bottom: i32::try_from(height).unwrap_or(i32::MAX),
            ..Default::default()
        };
        AdjustWindowRectEx(&mut outer, style, false, WINDOW_EX_STYLE(0))?;
        CreateWindowExW(
            WINDOW_EX_STYLE(0),
            CLASS,
            &HSTRING::from(title),
            style,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            outer.right - outer.left,
            outer.bottom - outer.top,
            None,
            None,
            Some(instance.into()),
            None,
        )
    }
}

fn state<'a>(hwnd: HWND) -> Option<&'a HostState> {
    // SAFETY: GWLP_USERDATA holds the box `HostWindow::create` leaked, freed only at WM_NCDESTROY on this thread.
    unsafe { (GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *const HostState).as_ref() }
}

fn lay_out(hwnd: HWND, state: &HostState) {
    let screen = state.screen.get();
    let mut area = RECT::default();
    // SAFETY: a plain query of our own window.
    if screen == 0 || unsafe { GetClientRect(hwnd, &mut area) }.is_err() {
        return;
    }
    let area = (
        u32::try_from(area.right).unwrap_or(0),
        u32::try_from(area.bottom).unwrap_or(0),
    );
    let (x, y, width, height) = fit(state.content.get(), area);
    super::place_window(screen, x, y, width, height);
    if let Some(layout) = state.layout.take() {
        layout(width, height);
        state.layout.set(Some(layout));
    }
}

fn obey(hwnd: HWND, state: &HostState) {
    while let Ok(order) = state.orders.try_recv() {
        match order {
            Order::Content(width, height) => {
                state.content.set((width, height));
                lay_out(hwnd, state);
            }
            Order::Cursor(name) => super::show_cursor(state.screen.get(), &name),
            Order::Close => end(hwnd),
        }
    }
}

fn end(hwnd: HWND) {
    // SAFETY: hides our own window and ends its thread's message loop.
    unsafe {
        let _ = ShowWindow(hwnd, SW_HIDE);
        PostQuitMessage(0);
    }
}

extern "system" fn procedure(hwnd: HWND, message: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    let Some(state) = state(hwnd) else {
        // SAFETY: default handling of a message of our window.
        return unsafe { DefWindowProcW(hwnd, message, wparam, lparam) };
    };
    match message {
        WAKE => obey(hwnd, state),
        WM_SIZE => lay_out(hwnd, state),
        WM_CLOSE => end(hwnd),
        WM_SETFOCUS if state.screen.get() != 0 => {
            // SAFETY: passes the keyboard to our child window.
            let _ = unsafe { SetFocus(Some(handle(state.screen.get()))) };
        }
        // SAFETY: frees the state `HostWindow::create` leaked, once, on the window's own thread.
        WM_NCDESTROY => unsafe {
            let raw = SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0) as *mut HostState;
            if !raw.is_null() {
                drop(Box::from_raw(raw));
            }
            return DefWindowProcW(hwnd, message, wparam, lparam);
        },
        // SAFETY: default handling of a message of our window.
        _ => return unsafe { DefWindowProcW(hwnd, message, wparam, lparam) },
    }
    LRESULT(0)
}
