//! Facts about other processes: who is on the other end of a pipe, and ending a leftover process of ours.

use std::io;
use std::path::Path;

/// The process id of the client connected to a server pipe (Windows) or socket.
pub fn client_pid(stream: &crate::pipe::ServerStream) -> io::Result<u32> {
    sys::client_pid(stream)
}

/// Ends the process `pid` when its executable is `image` (a process left from an earlier run of the service);
/// returns whether it ended one. A process with another image (the id was reused) is left alone.
pub fn terminate_if_image(pid: u32, image: &Path) -> io::Result<bool> {
    sys::terminate_if_image(pid, image)
}

#[cfg(windows)]
mod sys {
    use std::io;
    use std::os::windows::io::AsRawHandle;
    use std::path::Path;

    use windows_sys::Win32::Foundation::{CloseHandle, HANDLE};
    use windows_sys::Win32::System::Pipes::GetNamedPipeClientProcessId;
    use windows_sys::Win32::System::Threading::{
        OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_TERMINATE,
        QueryFullProcessImageNameW, TerminateProcess,
    };

    pub(super) fn client_pid(stream: &crate::pipe::ServerStream) -> io::Result<u32> {
        let mut pid = 0u32;
        // SAFETY: the pipe handle is kept open by `stream`; `pid` receives the id.
        if unsafe { GetNamedPipeClientProcessId(stream.as_raw_handle().cast(), &mut pid) } == 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(pid)
    }

    fn image_of(process: HANDLE) -> io::Result<String> {
        let mut buffer = [0u16; 1024];
        let mut size = buffer.len() as u32;
        // SAFETY: `buffer` holds `size` UTF-16 units; the handle has PROCESS_QUERY_LIMITED_INFORMATION.
        if unsafe {
            QueryFullProcessImageNameW(process, PROCESS_NAME_WIN32, buffer.as_mut_ptr(), &mut size)
        } == 0
        {
            return Err(io::Error::last_os_error());
        }
        Ok(String::from_utf16_lossy(&buffer[..size as usize]))
    }

    pub(super) fn terminate_if_image(pid: u32, image: &Path) -> io::Result<bool> {
        // SAFETY: opening a process by id; a null handle means it is gone or not ours.
        let process = unsafe {
            OpenProcess(
                PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_TERMINATE,
                0,
                pid,
            )
        };
        if process.is_null() {
            return Ok(false);
        }
        let same = image_of(process)
            .map(|name| Path::new(&name) == image)
            .unwrap_or(false);
        // SAFETY: the handle opened above; terminated only when the image matches; closed once.
        let ended = same && unsafe { TerminateProcess(process, 1) } != 0;
        // SAFETY: closes the handle opened above.
        unsafe { CloseHandle(process) };
        Ok(ended)
    }
}

#[cfg(not(windows))]
mod sys {
    use std::io;
    use std::path::Path;

    pub(super) fn client_pid(_: &crate::pipe::ServerStream) -> io::Result<u32> {
        Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "peer credentials come with the macOS stage",
        ))
    }

    pub(super) fn terminate_if_image(_: u32, _: &Path) -> io::Result<bool> {
        Ok(false)
    }
}
