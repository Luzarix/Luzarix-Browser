//! A job object whose processes end when its last handle closes (Windows).

use std::io;
use std::os::windows::io::{AsRawHandle, RawHandle};
use std::ptr;

use windows_sys::Win32::Foundation::{CloseHandle, HANDLE};
use windows_sys::Win32::System::JobObjects::{
    AssignProcessToJobObject, CreateJobObjectW, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
    JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JobObjectExtendedLimitInformation,
    SetInformationJobObject,
};

/// A group of processes; dropping it ends every process in it (and every process they started).
#[derive(Debug)]
pub struct ProcessGroup {
    job: HANDLE,
}

// SAFETY: the job handle may be used and closed from any thread.
unsafe impl Send for ProcessGroup {}
// SAFETY: the methods only pass the handle to thread-safe Win32 calls.
unsafe impl Sync for ProcessGroup {}

impl ProcessGroup {
    /// A new, empty group.
    pub fn new() -> io::Result<ProcessGroup> {
        // SAFETY: an unnamed job with default security; the handle is owned by the result.
        let job = unsafe { CreateJobObjectW(ptr::null(), ptr::null()) };
        if job.is_null() {
            return Err(io::Error::last_os_error());
        }
        let group = ProcessGroup { job };
        // SAFETY: an all-zero JOBOBJECT_EXTENDED_LIMIT_INFORMATION is a valid value.
        let mut limits: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = unsafe { std::mem::zeroed() };
        limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        // SAFETY: `limits` is the structure of the information class and lives across the call.
        let set = unsafe {
            SetInformationJobObject(
                group.job,
                JobObjectExtendedLimitInformation,
                (&raw const limits).cast(),
                std::mem::size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
            )
        };
        if set == 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(group)
    }

    /// Puts a started process into the group; processes it starts later join it too.
    pub fn assign(&self, process: &impl AsRawHandle) -> io::Result<()> {
        self.assign_raw(process.as_raw_handle())
    }

    /// Puts a process given by its raw handle into the group.
    pub fn assign_raw(&self, process: RawHandle) -> io::Result<()> {
        // SAFETY: both handles are valid; the process handle stays owned by the caller.
        if unsafe { AssignProcessToJobObject(self.job, process.cast()) } == 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(())
    }
}

impl Drop for ProcessGroup {
    fn drop(&mut self) {
        // SAFETY: the job handle created in `new`, closed once; closing it ends the processes.
        unsafe { CloseHandle(self.job) };
    }
}
