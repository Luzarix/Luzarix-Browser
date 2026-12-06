//! The Windows report: a vectored exception handler for access violations. It runs on the faulting thread, so the
//! stack it scans is that thread's own (between the faulting stack pointer and the thread's stack base).

use std::fmt::Write as _;
use std::sync::Once;

use windows_sys::Win32::Foundation::{EXCEPTION_ACCESS_VIOLATION, HMODULE};
use windows_sys::Win32::System::Diagnostics::Debug::{
    AddVectoredExceptionHandler, EXCEPTION_POINTERS,
};
use windows_sys::Win32::System::LibraryLoader::{
    GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS, GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT,
    GetModuleFileNameW, GetModuleHandleExW,
};
use windows_sys::Win32::System::Threading::{GetCurrentThreadId, GetCurrentThreadStackLimits};

const CONTINUE_SEARCH: i32 = 0;
/// Stack words scanned above the faulting stack pointer.
const SCAN_WORDS: usize = 2048;
/// Return addresses reported at most.
const MAX_FRAMES: usize = 24;

pub(super) fn install() {
    static ONCE: Once = Once::new();
    // SAFETY: the handler only reads the exception record and the faulting thread's own stack.
    ONCE.call_once(|| unsafe {
        AddVectoredExceptionHandler(1, Some(report));
    });
}

unsafe extern "system" fn report(pointers: *mut EXCEPTION_POINTERS) -> i32 {
    // SAFETY: Windows passes valid exception pointers (record and context) to a vectored handler.
    let (record, context) = unsafe { (&*(*pointers).ExceptionRecord, &*(*pointers).ContextRecord) };
    if record.ExceptionCode != EXCEPTION_ACCESS_VIOLATION {
        return CONTINUE_SEARCH;
    }
    let address = record.ExceptionAddress as usize;
    let (write, target) = (
        record.ExceptionInformation[0],
        record.ExceptionInformation[1],
    );
    let mut text = format!(
        "ACCESS VIOLATION at {} ({} {target:#x}), thread {} {:?}\n",
        place(address),
        if write == 1 { "writing" } else { "reading" },
        // SAFETY: a plain query of the calling thread.
        unsafe { GetCurrentThreadId() },
        std::thread::current().name(),
    );
    #[cfg(target_arch = "x86_64")]
    stack_scan(context.Rsp as usize, &mut text);
    #[cfg(not(target_arch = "x86_64"))]
    let _ = context;
    eprint!("{text}");
    CONTINUE_SEARCH
}

/// Return-address candidates on the stack: words above `rsp` that point into a loaded module.
fn stack_scan(rsp: usize, text: &mut String) {
    let (mut low, mut high) = (0usize, 0usize);
    // SAFETY: the limits of the calling (faulting) thread's stack, written into two locals.
    unsafe { GetCurrentThreadStackLimits(&mut low, &mut high) };
    if rsp < low || rsp >= high {
        return;
    }
    let end = high.min(rsp + SCAN_WORDS * 8);
    let mut frames = 0;
    for at in (rsp..end).step_by(8) {
        // SAFETY: `at` lies between the stack pointer and the stack base of this thread: committed, readable memory.
        let word = unsafe { std::ptr::read_volatile(at as *const usize) };
        if let Some(name) = module_of(word) {
            let _ = writeln!(text, "  stack {at:#x}: {name}");
            frames += 1;
            if frames == MAX_FRAMES {
                break;
            }
        }
    }
}

/// `module+offset` of an address, or the bare address.
fn place(address: usize) -> String {
    module_of(address).unwrap_or_else(|| format!("{address:#x}"))
}

fn module_of(address: usize) -> Option<String> {
    let mut module: HMODULE = std::ptr::null_mut();
    let mut name = [0u16; 260];
    let flags =
        GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS | GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT;
    // SAFETY: `address` is only used to look its module up; the name buffer is ours and its length is passed.
    unsafe {
        if address < 0x10000 || GetModuleHandleExW(flags, address as *const u16, &mut module) == 0 {
            return None;
        }
        let length = GetModuleFileNameW(module, name.as_mut_ptr(), name.len() as u32) as usize;
        let path = String::from_utf16_lossy(&name[..length]);
        let file = path.rsplit('\\').next().unwrap_or(&path).to_string();
        Some(format!("{file}+{:#x}", address - module as usize))
    }
}
