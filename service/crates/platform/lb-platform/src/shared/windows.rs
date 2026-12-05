//! Windows: file mappings backed by the pagefile, auto-reset events, QueryPerformanceCounter.

use std::ffi::OsStr;
use std::io;
use std::os::windows::ffi::OsStrExt;
use std::ptr;
use std::sync::atomic::{AtomicU32, AtomicU64};
use std::time::Duration;

use windows_sys::Win32::Foundation::{
    CloseHandle, ERROR_ALREADY_EXISTS, GetLastError, HANDLE, INVALID_HANDLE_VALUE, WAIT_OBJECT_0,
};
use windows_sys::Win32::System::Memory::{
    CreateFileMappingW, FILE_MAP_ALL_ACCESS, MEMORY_BASIC_INFORMATION, MEMORY_MAPPED_VIEW_ADDRESS,
    MapViewOfFile, OpenFileMappingW, PAGE_READWRITE, UnmapViewOfFile, VirtualQuery,
};
use windows_sys::Win32::System::Performance::{QueryPerformanceCounter, QueryPerformanceFrequency};
use windows_sys::Win32::System::Threading::{
    CreateEventW, EVENT_MODIFY_STATE, OpenEventW, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION,
    PROCESS_SYNCHRONIZE, SYNCHRONIZATION_SYNCHRONIZE, SetEvent, WaitForSingleObject,
};

fn wide(text: &str) -> Vec<u16> {
    OsStr::new(text).encode_wide().chain(Some(0)).collect()
}

fn checked(handle: HANDLE) -> io::Result<HANDLE> {
    if handle.is_null() {
        Err(io::Error::last_os_error())
    } else {
        Ok(handle)
    }
}

pub(super) struct Section {
    mapping: HANDLE,
    view: *mut u8,
    len: usize,
}

// SAFETY: the view is process-wide memory; every access goes through atomics or volatile copies,
// so sharing the mapping between threads adds nothing the other process does not already do.
unsafe impl Send for Section {}
// SAFETY: as above.
unsafe impl Sync for Section {}

impl Section {
    pub(super) fn create(name: &str, len: usize) -> io::Result<(Section, bool)> {
        let name = wide(name);
        let size = len as u64;
        // SAFETY: a pagefile-backed mapping (INVALID_HANDLE_VALUE) with default security; the name
        // is NUL-terminated UTF-16.
        let mapping = checked(unsafe {
            CreateFileMappingW(
                INVALID_HANDLE_VALUE,
                ptr::null(),
                PAGE_READWRITE,
                (size >> 32) as u32,
                size as u32,
                name.as_ptr(),
            )
        })?;
        // SAFETY: reads the calling thread's last error, set by CreateFileMappingW above.
        let existed = unsafe { GetLastError() } == ERROR_ALREADY_EXISTS;
        Ok((Self::map(mapping)?, existed))
    }

    pub(super) fn open(name: &str) -> io::Result<Section> {
        let name = wide(name);
        // SAFETY: the name is NUL-terminated UTF-16.
        let mapping = checked(unsafe { OpenFileMappingW(FILE_MAP_ALL_ACCESS, 0, name.as_ptr()) })?;
        Self::map(mapping)
    }

    /// Maps the whole section; its size is the size of the mapped region.
    fn map(mapping: HANDLE) -> io::Result<Section> {
        // SAFETY: `mapping` is a valid mapping handle we own; size 0 maps the whole section.
        let view = unsafe { MapViewOfFile(mapping, FILE_MAP_ALL_ACCESS, 0, 0, 0) }.Value as *mut u8;
        if view.is_null() {
            let error = io::Error::last_os_error();
            // SAFETY: we own the handle and nothing else refers to it.
            unsafe { CloseHandle(mapping) };
            return Err(error);
        }
        // SAFETY: MEMORY_BASIC_INFORMATION is plain data; VirtualQuery fills it for our view.
        let mut info: MEMORY_BASIC_INFORMATION = unsafe { std::mem::zeroed() };
        // SAFETY: `view` is the base of the view just mapped; `info` is writable and sized.
        unsafe { VirtualQuery(view as _, &mut info, size_of::<MEMORY_BASIC_INFORMATION>()) };
        Ok(Section {
            mapping,
            view,
            len: info.RegionSize,
        })
    }

    pub(super) fn len(&self) -> usize {
        self.len
    }

    pub(super) fn u32_at(&self, offset: usize) -> &AtomicU32 {
        // SAFETY: the caller checked range and alignment; the view lives as long as `self`.
        unsafe { AtomicU32::from_ptr(self.view.add(offset).cast()) }
    }

    pub(super) fn u64_at(&self, offset: usize) -> &AtomicU64 {
        // SAFETY: as in `u32_at`.
        unsafe { AtomicU64::from_ptr(self.view.add(offset).cast()) }
    }

    /// Volatile copy out, eight bytes at a time where the view is aligned (frame slots are).
    pub(super) fn read(&self, offset: usize, dst: &mut [u8]) {
        let (words, rest): (&mut [[u8; 8]], &mut [u8]) = if offset.is_multiple_of(8) {
            dst.as_chunks_mut()
        } else {
            (&mut [], dst)
        };
        let tail = words.len() * 8;
        for (index, word) in words.iter_mut().enumerate() {
            let at = self.view.wrapping_add(offset + index * 8).cast::<u64>();
            // SAFETY: the caller checked the range; `offset` is 8-aligned and the view page-aligned.
            *word = unsafe { ptr::read_volatile(at) }.to_ne_bytes();
        }
        for (index, byte) in rest.iter_mut().enumerate() {
            // SAFETY: the caller checked that `offset..offset + dst.len()` is inside the view.
            *byte = unsafe { ptr::read_volatile(self.view.add(offset + tail + index)) };
        }
    }

    /// Volatile copy in, eight bytes at a time where the view is aligned.
    pub(super) fn write(&self, offset: usize, src: &[u8]) {
        let (words, rest): (&[[u8; 8]], &[u8]) = if offset.is_multiple_of(8) {
            src.as_chunks()
        } else {
            (&[], src)
        };
        let tail = words.len() * 8;
        for (index, word) in words.iter().enumerate() {
            let at = self.view.wrapping_add(offset + index * 8).cast::<u64>();
            // SAFETY: the caller checked the range; `offset` is 8-aligned and the view page-aligned.
            unsafe { ptr::write_volatile(at, u64::from_ne_bytes(*word)) };
        }
        for (index, byte) in rest.iter().enumerate() {
            // SAFETY: the caller checked that `offset..offset + src.len()` is inside the view.
            unsafe { ptr::write_volatile(self.view.add(offset + tail + index), *byte) };
        }
    }

    pub(super) fn as_ptr(&self, offset: usize) -> *const u8 {
        self.view.wrapping_add(offset)
    }
}

impl Drop for Section {
    fn drop(&mut self) {
        // SAFETY: the view and the mapping are ours; no reference into the view outlives `self`.
        unsafe {
            UnmapViewOfFile(MEMORY_MAPPED_VIEW_ADDRESS {
                Value: self.view.cast(),
            });
            CloseHandle(self.mapping);
        }
    }
}

pub(super) struct Event {
    handle: HANDLE,
}

// SAFETY: event handles may be used from any thread.
unsafe impl Send for Event {}
// SAFETY: as above; SetEvent and waits are thread-safe.
unsafe impl Sync for Event {}

impl Event {
    pub(super) fn create(name: &str) -> io::Result<Event> {
        let name = wide(name);
        // SAFETY: an auto-reset (manual = 0), unsignalled event with default security.
        let handle = checked(unsafe { CreateEventW(ptr::null(), 0, 0, name.as_ptr()) })?;
        Ok(Event { handle })
    }

    pub(super) fn open(name: &str) -> io::Result<Event> {
        let name = wide(name);
        let access = EVENT_MODIFY_STATE | SYNCHRONIZATION_SYNCHRONIZE;
        // SAFETY: the name is NUL-terminated UTF-16.
        let handle = checked(unsafe { OpenEventW(access, 0, name.as_ptr()) })?;
        Ok(Event { handle })
    }

    pub(super) fn set(&self) {
        // SAFETY: `handle` is an event handle we own.
        unsafe { SetEvent(self.handle) };
    }

    pub(super) fn wait(&self, timeout: Duration) -> bool {
        let millis = u32::try_from(timeout.as_millis()).unwrap_or(u32::MAX - 1);
        // SAFETY: `handle` is an event handle we own.
        unsafe { WaitForSingleObject(self.handle, millis) == WAIT_OBJECT_0 }
    }

    pub(super) fn raw(&self) -> isize {
        self.handle as isize
    }
}

impl Drop for Event {
    fn drop(&mut self) {
        // SAFETY: we own the handle.
        unsafe { CloseHandle(self.handle) };
    }
}

pub(super) fn process_alive(pid: u32) -> bool {
    let access = PROCESS_SYNCHRONIZE | PROCESS_QUERY_LIMITED_INFORMATION;
    // SAFETY: plain call; a null handle means no such process or no access.
    let handle = unsafe { OpenProcess(access, 0, pid) };
    if handle.is_null() {
        // ERROR_INVALID_PARAMETER: no such process; anything else (access denied): it exists.
        // SAFETY: reads the calling thread's last error.
        return unsafe { GetLastError() } != 87;
    }
    // SAFETY: `handle` was just opened with SYNCHRONIZE; a signalled process has exited.
    let exited = unsafe { WaitForSingleObject(handle, 0) } == WAIT_OBJECT_0;
    // SAFETY: we own the handle.
    unsafe { CloseHandle(handle) };
    !exited
}

pub(super) fn monotonic_us() -> u64 {
    let (mut counter, mut frequency) = (0i64, 0i64);
    // SAFETY: both calls write one i64; they cannot fail on Windows XP and later.
    unsafe {
        QueryPerformanceCounter(&mut counter);
        QueryPerformanceFrequency(&mut frequency);
    }
    (i128::from(counter) * 1_000_000 / i128::from(frequency.max(1))) as u64
}
