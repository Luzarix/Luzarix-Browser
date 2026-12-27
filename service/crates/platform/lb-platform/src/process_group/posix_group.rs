//! A process group killed on drop (macOS). Verified on macOS: no.

use std::io;
use std::sync::Mutex;

/// A group of processes; dropping it sends SIGKILL to every process group it holds.
#[derive(Debug, Default)]
pub struct ProcessGroup {
    groups: Mutex<Vec<i32>>,
}

impl ProcessGroup {
    /// A new, empty group.
    pub fn new() -> io::Result<ProcessGroup> {
        Ok(ProcessGroup::default())
    }

    /// Adds a process started as the leader of its own process group (`process_group(0)` of the command).
    pub fn assign_pid(&self, pid: u32) -> io::Result<()> {
        let pid =
            i32::try_from(pid).map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "pid"))?;
        self.groups
            .lock()
            .map_err(|_| io::Error::other("poisoned"))?
            .push(pid);
        Ok(())
    }

    /// The ids of the processes in the group now (macOS stage).
    pub fn pids(&self) -> io::Result<Vec<u32>> {
        Err(io::ErrorKind::Unsupported.into())
    }

    /// Lets a group that is asked to end go before other programs: not without the rights of root here.
    pub fn hurry(&self) -> io::Result<()> {
        Ok(())
    }
}

impl Drop for ProcessGroup {
    fn drop(&mut self) {
        if let Ok(groups) = self.groups.lock() {
            for &group in groups.iter() {
                // SAFETY: killpg with a process group id we started; errors (already gone) are ignored.
                unsafe { libc::killpg(group, libc::SIGKILL) };
            }
        }
    }
}
