//! Reading the registry: string, multi-string and 64-bit values, the names of a key's values and subkeys.

use std::ptr;

use windows_sys::Win32::Foundation::ERROR_SUCCESS;
use windows_sys::Win32::System::Registry::{
    HKEY, KEY_READ, RRF_RT_REG_MULTI_SZ, RRF_RT_REG_QWORD, RRF_RT_REG_SZ, RegCloseKey,
    RegEnumKeyExW, RegEnumValueW, RegGetValueW, RegOpenKeyExW,
};

use super::wide::wide;

fn utf16(buffer: &[u16]) -> String {
    let len = buffer.iter().position(|&c| c == 0).unwrap_or(buffer.len());
    String::from_utf16_lossy(&buffer[..len])
}

fn raw(root: HKEY, key: &str, value: &str, kind: u32) -> Option<Vec<u16>> {
    let (key, value) = (wide(key), wide(value));
    let mut size = 0u32;
    // SAFETY: NUL-terminated names; a null buffer asks for the size only.
    let status = unsafe {
        RegGetValueW(
            root,
            key.as_ptr(),
            value.as_ptr(),
            kind,
            ptr::null_mut(),
            ptr::null_mut(),
            &mut size,
        )
    };
    if status != ERROR_SUCCESS || size == 0 {
        return None;
    }
    let mut buffer = vec![0u16; (size as usize).div_ceil(2) + 1];
    // SAFETY: `buffer` holds at least `size` bytes.
    let status = unsafe {
        RegGetValueW(
            root,
            key.as_ptr(),
            value.as_ptr(),
            kind,
            ptr::null_mut(),
            buffer.as_mut_ptr().cast(),
            &mut size,
        )
    };
    (status == ERROR_SUCCESS).then_some(buffer)
}

/// A string value.
pub(crate) fn string(root: HKEY, key: &str, value: &str) -> Option<String> {
    raw(root, key, value, RRF_RT_REG_SZ).map(|b| utf16(&b))
}

/// A 64-bit value.
pub(crate) fn quad(root: HKEY, key: &str, value: &str) -> Option<u64> {
    let words = raw(root, key, value, RRF_RT_REG_QWORD)?;
    let parts = words.get(..4)?;
    Some(
        parts
            .iter()
            .rev()
            .fold(0, |number, word| (number << 16) | u64::from(*word)),
    )
}

/// A multi-string value.
pub(crate) fn strings(root: HKEY, key: &str, value: &str) -> Vec<String> {
    let Some(buffer) = raw(root, key, value, RRF_RT_REG_MULTI_SZ) else {
        return Vec::new();
    };
    buffer
        .split(|&c| c == 0)
        .filter(|s| !s.is_empty())
        .map(String::from_utf16_lossy)
        .collect()
}

struct Opened(HKEY);

impl Drop for Opened {
    fn drop(&mut self) {
        // SAFETY: a key opened by `open`, closed once.
        unsafe { RegCloseKey(self.0) };
    }
}

fn open(root: HKEY, key: &str) -> Option<Opened> {
    let key = wide(key);
    let mut handle: HKEY = ptr::null_mut();
    // SAFETY: NUL-terminated name; `handle` receives an owned key.
    let status = unsafe { RegOpenKeyExW(root, key.as_ptr(), 0, KEY_READ, &mut handle) };
    (status == ERROR_SUCCESS).then_some(Opened(handle))
}

/// The names of a key's subkeys.
pub(crate) fn subkeys(root: HKEY, key: &str) -> Vec<String> {
    let Some(opened) = open(root, key) else {
        return Vec::new();
    };
    let mut names = Vec::new();
    for index in 0.. {
        let mut name = [0u16; 256];
        let mut len = name.len() as u32;
        // SAFETY: `name` holds `len` characters; optional out-parameters are null.
        let status = unsafe {
            RegEnumKeyExW(
                opened.0,
                index,
                name.as_mut_ptr(),
                &mut len,
                ptr::null(),
                ptr::null_mut(),
                ptr::null_mut(),
                ptr::null_mut(),
            )
        };
        if status != ERROR_SUCCESS {
            break;
        }
        names.push(utf16(&name[..len as usize]));
    }
    names
}

/// The names of a key's values.
pub(crate) fn value_names(root: HKEY, key: &str) -> Vec<String> {
    let Some(opened) = open(root, key) else {
        return Vec::new();
    };
    let mut names = Vec::new();
    for index in 0.. {
        let mut name = [0u16; 512];
        let mut len = name.len() as u32;
        // SAFETY: `name` holds `len` characters; the data is not read.
        let status = unsafe {
            RegEnumValueW(
                opened.0,
                index,
                name.as_mut_ptr(),
                &mut len,
                ptr::null(),
                ptr::null_mut(),
                ptr::null_mut(),
                ptr::null_mut(),
            )
        };
        if status != ERROR_SUCCESS {
            break;
        }
        names.push(utf16(&name[..len as usize]));
    }
    names
}
