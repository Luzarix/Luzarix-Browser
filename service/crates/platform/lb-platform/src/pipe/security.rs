//! The current user's SID and a security descriptor that grants that user alone.

use std::ffi::c_void;
use std::io;
use std::os::windows::io::AsRawHandle;
use std::ptr;

use windows_sys::Win32::Foundation::{CloseHandle, HANDLE, LocalFree};
use windows_sys::Win32::Security::Authorization::{
    ConvertSecurityDescriptorToStringSecurityDescriptorW, ConvertSidToStringSidW,
    ConvertStringSecurityDescriptorToSecurityDescriptorW, GetSecurityInfo, SDDL_REVISION_1,
    SE_KERNEL_OBJECT,
};
use windows_sys::Win32::Security::{
    DACL_SECURITY_INFORMATION, GetTokenInformation, SECURITY_ATTRIBUTES, TOKEN_QUERY, TOKEN_USER,
    TokenUser,
};
use windows_sys::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};

use crate::win::wide::{from_wide, wide};

fn ok(result: i32) -> io::Result<()> {
    if result == 0 {
        Err(io::Error::last_os_error())
    } else {
        Ok(())
    }
}

/// The current user's security identifier (`S-1-5-21-…`).
pub fn current_user_sid() -> io::Result<String> {
    let mut token: HANDLE = ptr::null_mut();
    // SAFETY: the pseudo handle of this process; `token` receives a handle closed below.
    ok(unsafe { OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) })?;
    let sid = token_user_sid(token);
    // SAFETY: `token` is the handle opened above, closed once.
    unsafe { CloseHandle(token) };
    sid
}

fn token_user_sid(token: HANDLE) -> io::Result<String> {
    let mut needed = 0u32;
    // SAFETY: a size query without a buffer; it sets `needed`.
    unsafe { GetTokenInformation(token, TokenUser, ptr::null_mut(), 0, &mut needed) };
    let mut buffer = vec![0u64; (needed as usize).div_ceil(8).max(1)];
    // SAFETY: `buffer` holds at least `needed` bytes and is aligned for TOKEN_USER.
    ok(unsafe {
        GetTokenInformation(
            token,
            TokenUser,
            buffer.as_mut_ptr().cast(),
            needed,
            &mut needed,
        )
    })?;
    // SAFETY: GetTokenInformation(TokenUser) filled the buffer with a TOKEN_USER.
    let user = unsafe { &*buffer.as_ptr().cast::<TOKEN_USER>() };
    let mut text = ptr::null_mut();
    // SAFETY: `user.User.Sid` points into `buffer`; `text` receives a LocalAlloc'd string.
    ok(unsafe { ConvertSidToStringSidW(user.User.Sid, &mut text) })?;
    // SAFETY: a NUL-terminated string from ConvertSidToStringSidW, freed once after reading.
    let sid = unsafe { from_wide(text) };
    // SAFETY: frees the string allocated above.
    unsafe { LocalFree(text.cast()) };
    Ok(sid)
}

/// Security attributes whose access list grants the current user alone (no inheritance from the parent).
pub(crate) struct UserOnly {
    descriptor: *mut c_void,
}

impl UserOnly {
    pub(crate) fn new() -> io::Result<UserOnly> {
        let sddl = wide(&format!("D:P(A;;GA;;;{})", current_user_sid()?));
        let mut descriptor = ptr::null_mut();
        // SAFETY: `sddl` is NUL-terminated; `descriptor` receives a LocalAlloc'd descriptor freed in Drop.
        ok(unsafe {
            ConvertStringSecurityDescriptorToSecurityDescriptorW(
                sddl.as_ptr(),
                SDDL_REVISION_1,
                &mut descriptor,
                ptr::null_mut(),
            )
        })?;
        Ok(UserOnly { descriptor })
    }

    /// Attributes that point at the descriptor; valid while `self` lives.
    pub(crate) fn attributes(&self) -> SECURITY_ATTRIBUTES {
        SECURITY_ATTRIBUTES {
            nLength: std::mem::size_of::<SECURITY_ATTRIBUTES>() as u32,
            lpSecurityDescriptor: self.descriptor,
            bInheritHandle: 0,
        }
    }
}

impl Drop for UserOnly {
    fn drop(&mut self) {
        // SAFETY: the descriptor allocated in `new`, freed once.
        unsafe { LocalFree(self.descriptor) };
    }
}

/// The access list of a kernel object handle as SDDL (`D:P(A;;FA;;;S-1-5-21-…)`), for checks and diagnostics.
pub fn describe_access(object: &impl AsRawHandle) -> io::Result<String> {
    let handle: HANDLE = object.as_raw_handle().cast();
    let mut descriptor = ptr::null_mut();
    // SAFETY: a handle kept open by `object`; only the DACL is asked; `descriptor` is LocalAlloc'd and freed below.
    let status = unsafe {
        GetSecurityInfo(
            handle,
            SE_KERNEL_OBJECT,
            DACL_SECURITY_INFORMATION,
            ptr::null_mut(),
            ptr::null_mut(),
            ptr::null_mut(),
            ptr::null_mut(),
            &mut descriptor,
        )
    };
    if status != 0 {
        return Err(io::Error::from_raw_os_error(status as i32));
    }
    let mut text = ptr::null_mut();
    // SAFETY: `descriptor` came from GetSecurityInfo; `text` receives a LocalAlloc'd string.
    let converted = unsafe {
        ConvertSecurityDescriptorToStringSecurityDescriptorW(
            descriptor,
            SDDL_REVISION_1,
            DACL_SECURITY_INFORMATION,
            &mut text,
            ptr::null_mut(),
        )
    };
    let result = ok(converted).map(|()| {
        // SAFETY: a NUL-terminated string from the conversion above.
        unsafe { from_wide(text) }
    });
    // SAFETY: both allocations above are freed once (LocalFree accepts null).
    unsafe {
        LocalFree(text.cast());
        LocalFree(descriptor);
    }
    result
}
