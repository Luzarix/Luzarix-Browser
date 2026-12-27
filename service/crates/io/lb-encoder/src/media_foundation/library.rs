//! The functions of `mfplat.dll`, loaded for the first stream. Windows Server and the "N" editions of Windows come
//! without Media Foundation, and a program that imports it does not even start there.

use std::ffi::c_void;
use std::sync::OnceLock;

use windows::Win32::Media::MediaFoundation::{
    IMFDXGIDeviceManager, IMFMediaBuffer, IMFMediaType, IMFSample, MFT_REGISTER_TYPE_INFO,
};
use windows::Win32::System::LibraryLoader::{
    GetProcAddress, LOAD_LIBRARY_SEARCH_SYSTEM32, LoadLibraryExW,
};
use windows::core::{GUID, HRESULT, PCSTR, s, w};

use super::mft::error;
use crate::error::EncoderError;

type Startup = unsafe extern "system" fn(u32, u32) -> HRESULT;
type Enumerate = unsafe extern "system" fn(
    GUID,
    u32,
    *const MFT_REGISTER_TYPE_INFO,
    *const MFT_REGISTER_TYPE_INFO,
    *mut *mut *mut c_void,
    *mut u32,
) -> HRESULT;
/// A function whose only answer is one new object. An `Option` of an interface has the form of a pointer to it.
type Create<T> = unsafe extern "system" fn(*mut Option<T>) -> HRESULT;
type CreateBuffer = unsafe extern "system" fn(u32, *mut Option<IMFMediaBuffer>) -> HRESULT;
type CreateManager =
    unsafe extern "system" fn(*mut u32, *mut Option<IMFDXGIDeviceManager>) -> HRESULT;

/// The functions an encoder needs, as `mfapi.h` declares them.
pub(super) struct Library {
    pub(super) startup: Startup,
    pub(super) enumerate: Enumerate,
    media_type: Create<IMFMediaType>,
    sample: Create<IMFSample>,
    buffer: CreateBuffer,
    device_manager: CreateManager,
}

/// The loaded library; it stays for the life of the process.
pub(super) fn library() -> Result<&'static Library, EncoderError> {
    static LOADED: OnceLock<Option<Library>> = OnceLock::new();
    LOADED.get_or_init(load).as_ref().ok_or_else(|| {
        EncoderError::Unavailable(
            "this Windows has no Media Foundation (Windows Server: add the feature of that name; Windows N: the Media \
             Feature Pack)"
                .into(),
        )
    })
}

fn load() -> Option<Library> {
    // SAFETY: Windows' own library from its own folder, never unloaded; every address is turned into the type that
    // `mfapi.h` gives the function of that name.
    unsafe {
        let module = LoadLibraryExW(w!("mfplat.dll"), None, LOAD_LIBRARY_SEARCH_SYSTEM32).ok()?;
        let function = |name: PCSTR| GetProcAddress(module, name);
        Some(Library {
            startup: std::mem::transmute(function(s!("MFStartup"))?),
            enumerate: std::mem::transmute(function(s!("MFTEnumEx"))?),
            media_type: std::mem::transmute(function(s!("MFCreateMediaType"))?),
            sample: std::mem::transmute(function(s!("MFCreateSample"))?),
            buffer: std::mem::transmute(function(s!("MFCreateMemoryBuffer"))?),
            device_manager: std::mem::transmute(function(s!("MFCreateDXGIDeviceManager"))?),
        })
    }
}

/// The object `call` puts into its place, or what `name` said.
fn made<T>(name: &str, call: impl FnOnce(*mut Option<T>) -> HRESULT) -> Result<T, EncoderError> {
    let mut made = None;
    call(&mut made).ok().map_err(|e| error(name, e))?;
    made.ok_or_else(|| EncoderError::Media(format!("{name}: no object")))
}

impl Library {
    pub(super) fn create_media_type(&self) -> Result<IMFMediaType, EncoderError> {
        // SAFETY: the function puts one object into the given place.
        made("MFCreateMediaType", |to| unsafe { (self.media_type)(to) })
    }

    pub(super) fn create_sample(&self) -> Result<IMFSample, EncoderError> {
        // SAFETY: as above.
        made("MFCreateSample", |to| unsafe { (self.sample)(to) })
    }

    /// A buffer for `size` bytes.
    pub(super) fn create_buffer(&self, size: u32) -> Result<IMFMediaBuffer, EncoderError> {
        // SAFETY: as above.
        made("MFCreateMemoryBuffer", |to| unsafe {
            (self.buffer)(size, to)
        })
    }

    /// A device manager and the token its device is set with.
    pub(super) fn create_device_manager(
        &self,
    ) -> Result<(IMFDXGIDeviceManager, u32), EncoderError> {
        let mut token = 0u32;
        // SAFETY: as above; the token is a number of ours.
        let manager = made("MFCreateDXGIDeviceManager", |to| unsafe {
            (self.device_manager)(&mut token, to)
        })?;
        Ok((manager, token))
    }
}
