//! Starting a program that lives on its own (the service started by a client): no console, no inherited handles,
//! outside the starter's job or process group, so the starter's caller does not wait for it and closing the starter
//! does not end it.

use std::io;
use std::path::Path;

/// Starts `program` without arguments, detached from the caller; returns its process id.
pub fn spawn_detached(program: &Path) -> io::Result<u32> {
    sys::spawn_detached(program)
}

#[cfg(windows)]
mod sys {
    use std::io;
    use std::os::windows::ffi::OsStrExt;
    use std::path::Path;
    use std::ptr;

    use windows_sys::Win32::Foundation::{CloseHandle, ERROR_ACCESS_DENIED};
    use windows_sys::Win32::System::Threading::{
        CREATE_BREAKAWAY_FROM_JOB, CREATE_NEW_PROCESS_GROUP, CreateProcessW, DETACHED_PROCESS,
        PROCESS_CREATION_FLAGS, PROCESS_INFORMATION, STARTUPINFOW,
    };

    fn wide(text: &std::ffi::OsStr) -> Vec<u16> {
        text.encode_wide().chain(std::iter::once(0)).collect()
    }

    fn create(program: &Path, flags: PROCESS_CREATION_FLAGS) -> io::Result<u32> {
        let application = wide(program.as_os_str());
        let mut quoted = std::ffi::OsString::from("\"");
        quoted.push(program.as_os_str());
        quoted.push("\"");
        let mut command_line = wide(&quoted);
        let directory = program.parent().map(|dir| wide(dir.as_os_str()));
        // SAFETY: an all-zero STARTUPINFOW with its size set asks for no special startup data.
        let mut startup: STARTUPINFOW = unsafe { std::mem::zeroed() };
        startup.cb = std::mem::size_of::<STARTUPINFOW>() as u32;
        // SAFETY: an all-zero PROCESS_INFORMATION is a valid output buffer.
        let mut info: PROCESS_INFORMATION = unsafe { std::mem::zeroed() };
        // SAFETY: the strings are null-terminated and outlive the call; handles are not inherited (FALSE); the
        // environment of the caller is passed on (null); the returned handles are closed below.
        let created = unsafe {
            CreateProcessW(
                application.as_ptr(),
                command_line.as_mut_ptr(),
                ptr::null(),
                ptr::null(),
                0,
                flags,
                ptr::null(),
                directory.as_ref().map_or(ptr::null(), |dir| dir.as_ptr()),
                &startup,
                &mut info,
            )
        };
        if created == 0 {
            return Err(io::Error::last_os_error());
        }
        // SAFETY: both handles were returned by CreateProcessW and are closed once.
        unsafe {
            CloseHandle(info.hThread);
            CloseHandle(info.hProcess);
        }
        Ok(info.dwProcessId)
    }

    pub(super) fn spawn_detached(program: &Path) -> io::Result<u32> {
        let base = DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP;
        match create(program, base | CREATE_BREAKAWAY_FROM_JOB) {
            // The caller's job does not allow leaving it: start inside it.
            Err(error) if error.raw_os_error() == Some(ERROR_ACCESS_DENIED as i32) => {
                create(program, base)
            }
            other => other,
        }
    }
}

#[cfg(not(windows))]
mod sys {
    use std::io;
    use std::os::unix::process::CommandExt;
    use std::path::Path;
    use std::process::{Command, Stdio};

    pub(super) fn spawn_detached(program: &Path) -> io::Result<u32> {
        let child = Command::new(program)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .process_group(0)
            .spawn()?;
        Ok(child.id())
    }
}
