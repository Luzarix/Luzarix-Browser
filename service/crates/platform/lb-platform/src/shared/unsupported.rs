//! Hosts without the shared sections yet (macOS: stage E): every call reports `Unsupported`.

use std::io;
use std::sync::atomic::{AtomicU32, AtomicU64};
use std::time::{Duration, Instant};

fn unsupported() -> io::Error {
    io::Error::new(
        io::ErrorKind::Unsupported,
        "shared sections are not implemented on this host",
    )
}

pub(super) struct Section {
    never: std::convert::Infallible,
}

impl Section {
    pub(super) fn create(_name: &str, _len: usize) -> io::Result<(Section, bool)> {
        Err(unsupported())
    }

    pub(super) fn open(_name: &str) -> io::Result<Section> {
        Err(unsupported())
    }

    pub(super) fn len(&self) -> usize {
        match self.never {}
    }

    pub(super) fn u32_at(&self, _offset: usize) -> &AtomicU32 {
        match self.never {}
    }

    pub(super) fn u64_at(&self, _offset: usize) -> &AtomicU64 {
        match self.never {}
    }

    pub(super) fn read(&self, _offset: usize, _dst: &mut [u8]) {
        match self.never {}
    }

    pub(super) fn write(&self, _offset: usize, _src: &[u8]) {
        match self.never {}
    }

    pub(super) fn as_ptr(&self, _offset: usize) -> *const u8 {
        match self.never {}
    }
}

pub(super) struct Event {
    never: std::convert::Infallible,
}

impl Event {
    pub(super) fn create(_name: &str) -> io::Result<Event> {
        Err(unsupported())
    }

    pub(super) fn open(_name: &str) -> io::Result<Event> {
        Err(unsupported())
    }

    pub(super) fn set(&self) {
        match self.never {}
    }

    pub(super) fn wait(&self, _timeout: Duration) -> bool {
        match self.never {}
    }

    pub(super) fn raw(&self) -> isize {
        match self.never {}
    }
}

pub(super) fn process_alive(_pid: u32) -> bool {
    true
}

pub(super) fn monotonic_us() -> u64 {
    use std::sync::OnceLock;
    static START: OnceLock<Instant> = OnceLock::new();
    START.get_or_init(Instant::now).elapsed().as_micros() as u64
}
