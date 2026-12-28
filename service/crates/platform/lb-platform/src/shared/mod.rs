//! Named shared-memory sections and named events shared between processes of one user session, and the host
//! monotonic clock they timestamp with (frame rings, `docs/reference/frames.md`). The same code as the emulator's
//! `luz-platform::shared`, so both products' rings behave alike.
//!
//! Windows: pagefile-backed file mappings and auto-reset events in the `Local\` namespace; other hosts get
//! `Unsupported` on macOS for now.

use std::fmt;
use std::io;
use std::sync::atomic::{AtomicU32, AtomicU64};
use std::time::Duration;

#[cfg(windows)]
mod windows;
#[cfg(windows)]
use windows as sys;

#[cfg(not(windows))]
mod unsupported;
#[cfg(not(windows))]
use unsupported as sys;

/// A mapped view of a named shared-memory section.
///
/// The contents may change under the reader at any time (another process writes them): access
/// goes through atomics and volatile copies only, never through Rust references to the bytes.
pub struct SharedSection {
    inner: sys::Section,
}

impl fmt::Debug for SharedSection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SharedSection")
            .field("len", &self.len())
            .finish()
    }
}

impl SharedSection {
    /// Creates the section `name` of `len` bytes (zeroed), or opens it when it already exists:
    /// the flag tells which. An existing section keeps its own size (see [`SharedSection::len`]).
    pub fn create(name: &str, len: usize) -> io::Result<(SharedSection, bool)> {
        let (inner, existed) = sys::Section::create(name, len)?;
        Ok((SharedSection { inner }, existed))
    }

    /// Opens an existing section for reading and writing.
    pub fn open(name: &str) -> io::Result<SharedSection> {
        Ok(SharedSection {
            inner: sys::Section::open(name)?,
        })
    }

    /// Bytes mapped.
    pub fn len(&self) -> usize {
        self.inner.len()
    }

    /// Whether the mapping is empty (never for a valid section).
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// The aligned `u32` at `offset`. Panics when `offset` is out of range or not aligned.
    pub fn u32_at(&self, offset: usize) -> &AtomicU32 {
        self.check(offset, 4, 4);
        self.inner.u32_at(offset)
    }

    /// The aligned `u64` at `offset`. Panics when `offset` is out of range or not aligned.
    pub fn u64_at(&self, offset: usize) -> &AtomicU64 {
        self.check(offset, 8, 8);
        self.inner.u64_at(offset)
    }

    /// Copies `dst.len()` bytes from `offset` (volatile reads). Panics when out of range.
    pub fn read(&self, offset: usize, dst: &mut [u8]) {
        self.check(offset, dst.len(), 1);
        self.inner.read(offset, dst);
    }

    /// Copies `src` to `offset` (volatile writes). Panics when out of range.
    pub fn write(&self, offset: usize, src: &[u8]) {
        self.check(offset, src.len(), 1);
        self.inner.write(offset, src);
    }

    /// Address of `len` bytes at `offset`, for handing to an API that reads them itself (a GPU
    /// upload). The caller must treat the bytes as changing at any time. Panics when out of range.
    pub fn as_ptr(&self, offset: usize, len: usize) -> *const u8 {
        self.check(offset, len, 1);
        self.inner.as_ptr(offset)
    }

    fn check(&self, offset: usize, size: usize, align: usize) {
        let end = offset.checked_add(size);
        assert!(
            end.is_some_and(|end| end <= self.len()) && offset.is_multiple_of(align),
            "shared section access {offset}+{size} out of range or misaligned"
        );
    }
}

/// A named auto-reset event.
pub struct NamedEvent {
    inner: sys::Event,
}

impl fmt::Debug for NamedEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("NamedEvent(..)")
    }
}

impl NamedEvent {
    /// Creates the event `name` unsignalled, or opens it when it exists.
    pub fn create(name: &str) -> io::Result<NamedEvent> {
        Ok(NamedEvent {
            inner: sys::Event::create(name)?,
        })
    }

    /// Opens an existing event to signal and wait on it.
    pub fn open(name: &str) -> io::Result<NamedEvent> {
        Ok(NamedEvent {
            inner: sys::Event::open(name)?,
        })
    }

    /// Signals the event: one waiter wakes (auto-reset).
    pub fn set(&self) {
        self.inner.set();
    }

    /// Waits until the event is signalled or `timeout` passes; true when signalled.
    pub fn wait(&self, timeout: Duration) -> bool {
        self.inner.wait(timeout)
    }

    /// The OS handle (Windows `HANDLE` as an integer) for waiting on several objects at once.
    pub fn raw(&self) -> isize {
        self.inner.raw()
    }
}

/// Whether the process `pid` is still running (true when it cannot be told, e.g. access denied).
pub fn process_alive(pid: u32) -> bool {
    sys::process_alive(pid)
}

/// The host's monotonic clock in microseconds; the same base in every process of the host
/// (Windows: `QueryPerformanceCounter`).
pub fn monotonic_us() -> u64 {
    sys::monotonic_us()
}
