//! A reader that tells how far it is.

use std::io::Read;

/// Passes the bytes of `inner` on and tells the bytes done and in all after each read.
pub(crate) struct Counting<R: Read, F: FnMut(u64, u64)> {
    inner: R,
    done: u64,
    total: u64,
    tell: F,
}

impl<R: Read, F: FnMut(u64, u64)> Counting<R, F> {
    pub(crate) fn new(inner: R, total: u64, tell: F) -> Self {
        Counting {
            inner,
            done: 0,
            total,
            tell,
        }
    }
}

impl<R: Read, F: FnMut(u64, u64)> Read for Counting<R, F> {
    fn read(&mut self, buffer: &mut [u8]) -> std::io::Result<usize> {
        let read = self.inner.read(buffer)?;
        self.done += read as u64;
        (self.tell)(self.done, self.total);
        Ok(read)
    }
}
