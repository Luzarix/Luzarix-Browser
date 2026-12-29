//! What this program tells the desktop of the system.

/// Tells the desktop that programs have other icons now. Windows remembers the icon of a program by its path, and after
/// an update that puts a new program at the same path it would go on showing the old one. On macOS nothing is to be
/// said: an application is a folder there, and the system looks at its date.
pub fn icons_changed() {
    #[cfg(windows)]
    {
        use windows_sys::Win32::UI::Shell::{SHCNE_ASSOCCHANGED, SHCNF_IDLIST, SHChangeNotify};
        // SAFETY: this event takes no items, both pointers have to be null.
        unsafe {
            SHChangeNotify(
                SHCNE_ASSOCCHANGED as i32,
                SHCNF_IDLIST,
                std::ptr::null(),
                std::ptr::null(),
            );
        }
    }
}
