//! A crash report for tests that drive native code (the video encoder): on an access violation the handler prints
//! the faulting address, its module and the faulting thread's stack to stderr, then lets the crash go on. A
//! debugger changes the timing enough to hide a rare crash; this report does not.

use std::sync::Once;

use windows_sys::Win32::Foundation::{EXCEPTION_ACCESS_VIOLATION, HMODULE};
use windows_sys::Win32::System::Diagnostics::Debug::{
    AddVectoredExceptionHandler, EXCEPTION_POINTERS,
};
use windows_sys::Win32::System::LibraryLoader::{
    GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS, GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT,
    GetModuleFileNameW, GetModuleHandleExW,
};

const CONTINUE_SEARCH: i32 = 0;

/// Installs the handler once per process.
pub fn install() {
    static ONCE: Once = Once::new();
    // SAFETY: the handler is a plain function that only reads the exception record it is given.
    ONCE.call_once(|| unsafe {
        AddVectoredExceptionHandler(1, Some(report));
    });
}

unsafe extern "system" fn report(pointers: *mut EXCEPTION_POINTERS) -> i32 {
    // SAFETY: Windows passes valid exception pointers to a vectored handler.
    let record = unsafe { &*(*pointers).ExceptionRecord };
    if record.ExceptionCode != EXCEPTION_ACCESS_VIOLATION {
        return CONTINUE_SEARCH;
    }
    let address = record.ExceptionAddress as usize;
    let (write, target) = (
        record.ExceptionInformation[0],
        record.ExceptionInformation[1],
    );
    eprintln!(
        "ACCESS VIOLATION at {address:#x} in {} ({} {target:#x}), thread {:?}",
        module_of(address),
        if write == 1 { "writing" } else { "reading" },
        std::thread::current().name()
    );
    eprintln!("{}", std::backtrace::Backtrace::force_capture());
    CONTINUE_SEARCH
}

fn module_of(address: usize) -> String {
    let mut module: HMODULE = std::ptr::null_mut();
    let mut name = [0u16; 260];
    let flags =
        GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS | GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT;
    // SAFETY: `address` is only used to find its module; the name buffer is ours and its length is passed.
    unsafe {
        if GetModuleHandleExW(flags, address as *const u16, &mut module) == 0 {
            return "an unknown module".into();
        }
        let length = GetModuleFileNameW(module, name.as_mut_ptr(), name.len() as u32) as usize;
        String::from_utf16_lossy(&name[..length])
    }
}
