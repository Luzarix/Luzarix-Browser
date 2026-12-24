//! Whether the system's resolver was asked for a name. Windows keeps every question of its resolver for a while, also
//! the ones without an answer, so a name nobody else could have asked for tells whether a program went past the way it
//! was given. Verified on macOS: no (nothing to read there: `Unsupported`).

use std::io;

/// Whether the system's resolver keeps `name`: somebody on this computer asked it for that name lately.
pub fn holds(name: &str) -> io::Result<bool> {
    let name = name.trim_end_matches('.');
    Ok(sys::names()?
        .iter()
        .any(|kept| kept.trim_end_matches('.').eq_ignore_ascii_case(name)))
}

#[cfg(windows)]
mod sys {
    use std::io;
    use std::ptr;

    use windows_sys::Win32::NetworkManagement::Dns::{DnsFree, DnsFreeFlat};
    use windows_sys::Win32::System::LibraryLoader::{
        GetProcAddress, LOAD_LIBRARY_SEARCH_SYSTEM32, LoadLibraryExW,
    };

    use crate::win::wide::{from_wide, wide};

    /// An entry of the resolver's cache, as `ipconfig /displaydns` gets it.
    #[repr(C)]
    struct Entry {
        next: *mut Entry,
        name: *mut u16,
        kind: u16,
        length: u16,
        flags: u32,
    }

    type Table = unsafe extern "system" fn(*mut *mut Entry) -> i32;

    /// `DnsGetCacheDataTable`: exported by dnsapi.dll since Windows XP, but in no header, so it is looked up.
    fn table_function() -> io::Result<Table> {
        let library = wide("dnsapi.dll");
        // SAFETY: a system library by name from the system folder only; it stays loaded for the life of the process.
        let module = unsafe {
            LoadLibraryExW(
                library.as_ptr(),
                ptr::null_mut(),
                LOAD_LIBRARY_SEARCH_SYSTEM32,
            )
        };
        if module.is_null() {
            return Err(io::Error::last_os_error());
        }
        // SAFETY: a valid module and a NUL-terminated name.
        let found = unsafe { GetProcAddress(module, c"DnsGetCacheDataTable".as_ptr().cast()) }
            .ok_or_else(io::Error::last_os_error)?;
        // SAFETY: the function's real signature: BOOL WINAPI DnsGetCacheDataTable(entry **).
        Ok(unsafe { std::mem::transmute::<unsafe extern "system" fn() -> isize, Table>(found) })
    }

    pub(super) fn names() -> io::Result<Vec<String>> {
        let table = table_function()?;
        let mut at: *mut Entry = ptr::null_mut();
        // SAFETY: `at` receives the first entry of a list that is ours to free.
        if unsafe { table(&mut at) } == 0 {
            return Err(io::Error::other("the DNS client service keeps no names"));
        }
        let mut names = Vec::new();
        while !at.is_null() {
            // SAFETY: a live entry of the list; its name is NUL-terminated; both are blocks of their own, freed once
            // after the last use.
            unsafe {
                let next = (*at).next;
                if !(*at).name.is_null() {
                    names.push(from_wide((*at).name));
                    DnsFree((*at).name.cast(), DnsFreeFlat);
                }
                DnsFree(at.cast(), DnsFreeFlat);
                at = next;
            }
        }
        Ok(names)
    }

    #[cfg(test)]
    mod tests {
        use windows_sys::Win32::System::Memory::{GetProcessHeap, HeapValidate};

        #[test]
        fn the_list_is_freed_without_harm() {
            for _ in 0..200 {
                if super::names().is_err() {
                    return; // the DNS client service is off here
                }
            }
            // SAFETY: a look at the process heap, where the entries were allocated.
            assert_ne!(
                unsafe { HeapValidate(GetProcessHeap(), 0, std::ptr::null()) },
                0
            );
        }
    }
}

#[cfg(not(windows))]
mod sys {
    use std::io;

    pub(super) fn names() -> io::Result<Vec<String>> {
        Err(io::ErrorKind::Unsupported.into())
    }
}

#[cfg(all(test, windows))]
mod tests {
    use std::net::ToSocketAddrs;

    #[test]
    fn a_name_the_system_was_asked_for_is_kept() {
        let name = format!("lookup-{}.invalid.example.com", std::process::id());
        if super::holds(&name).is_err() {
            return; // the DNS client service is off here
        }
        assert!(!super::holds(&name).expect("names"), "nobody asked yet");
        let _ = (name.as_str(), 80).to_socket_addrs();
        if ("example.com", 80).to_socket_addrs().is_ok() {
            assert!(super::holds(&name).expect("names"), "asked a moment ago");
        }
    }
}
