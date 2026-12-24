//! The DNS names of this computer.

use std::ptr;

use windows_sys::Win32::System::SystemInformation::{
    COMPUTER_NAME_FORMAT, ComputerNameDnsFullyQualified, ComputerNameDnsHostname,
    GetComputerNameExW,
};

/// The host name alone and with the domain of the computer (the same twice without a domain).
pub(crate) fn dns_names() -> Vec<String> {
    [ComputerNameDnsHostname, ComputerNameDnsFullyQualified]
        .into_iter()
        .filter_map(name)
        .collect()
}

fn name(format: COMPUTER_NAME_FORMAT) -> Option<String> {
    let mut size = 0u32;
    // SAFETY: without a buffer the call only writes the size needed, the NUL included.
    unsafe { GetComputerNameExW(format, ptr::null_mut(), &mut size) };
    let mut buffer = vec![0u16; size as usize];
    // SAFETY: `buffer` holds `size` characters.
    let done = unsafe { GetComputerNameExW(format, buffer.as_mut_ptr(), &mut size) } != 0;
    // On success `size` is the length without the NUL.
    done.then(|| String::from_utf16_lossy(&buffer[..size as usize]))
}
