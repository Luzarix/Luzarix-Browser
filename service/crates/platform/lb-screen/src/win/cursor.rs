//! The pointer over the screen window: the system cursor nearest to the CSS name the page asks for (`page.cursor`).

use windows::Win32::UI::WindowsAndMessaging::{
    HCURSOR, IDC_APPSTARTING, IDC_ARROW, IDC_CROSS, IDC_HAND, IDC_HELP, IDC_IBEAM, IDC_NO,
    IDC_SIZEALL, IDC_SIZENESW, IDC_SIZENS, IDC_SIZENWSE, IDC_SIZEWE, IDC_WAIT, LoadCursorW,
};
use windows::core::PCWSTR;

/// The system cursor for a CSS name; `None` hides the pointer. Windows has no cursor for some names (`grab`, `zoom-in`,
/// a picture of the page's own): they get the nearest one, else the arrow.
fn resource(name: &str) -> Option<PCWSTR> {
    Some(match name {
        "none" => return None,
        "pointer" | "grab" | "grabbing" => IDC_HAND,
        "text" | "vertical-text" => IDC_IBEAM,
        "crosshair" | "cell" | "zoom-in" | "zoom-out" => IDC_CROSS,
        "wait" => IDC_WAIT,
        "progress" => IDC_APPSTARTING,
        "help" => IDC_HELP,
        "not-allowed" | "no-drop" => IDC_NO,
        "move" | "all-scroll" => IDC_SIZEALL,
        "e-resize" | "w-resize" | "ew-resize" | "col-resize" => IDC_SIZEWE,
        "n-resize" | "s-resize" | "ns-resize" | "row-resize" => IDC_SIZENS,
        "ne-resize" | "sw-resize" | "nesw-resize" => IDC_SIZENESW,
        "nw-resize" | "se-resize" | "nwse-resize" => IDC_SIZENWSE,
        _ => IDC_ARROW,
    })
}

/// The cursor for a CSS name.
pub(super) fn load(name: &str) -> Option<HCURSOR> {
    // SAFETY: a system cursor is shared and never freed.
    resource(name).and_then(|name| unsafe { LoadCursorW(None, name) }.ok())
}

#[cfg(test)]
mod tests {
    use super::{load, resource};
    use windows::Win32::UI::WindowsAndMessaging::{IDC_ARROW, IDC_IBEAM};

    #[test]
    fn names_have_system_cursors() {
        assert_eq!(resource("text"), Some(IDC_IBEAM));
        assert_eq!(resource("url"), Some(IDC_ARROW));
        assert!(resource("none").is_none() && load("none").is_none());
        assert!(load("pointer").is_some());
    }
}
