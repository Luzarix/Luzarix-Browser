//! A report of access violations for programs that drive native code (Media Foundation and GPU drivers in the
//! video encoder): the faulting place as `module+offset`, the faulting thread, and the return addresses found on
//! its stack — printed to stderr, after which the exception goes on as usual (a handler further up may still deal
//! with it). Names the DLL of a rare crash that a debugger's timing hides. Windows only; nothing elsewhere yet.

#[cfg(windows)]
mod windows;

/// Installs the report once per process.
pub fn install() {
    #[cfg(windows)]
    windows::install();
}
