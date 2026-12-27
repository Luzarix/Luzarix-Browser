//! The functions of `mfplat.dll`, loaded for the first stream. Windows Server and the "N" editions of Windows come
//! without Media Foundation, and a program that imports it does not even start there.

use std::ffi::c_void;
use std::mem::transmute;
use std::sync::OnceLock;

use windows::Win32::Media::MediaFoundation::{
    IMFActivate, IMFDXGIDeviceManager, IMFMediaBuffer, IMFMediaType, IMFSample,
    MFT_CATEGORY_VIDEO_ENCODER, MFT_ENUM_FLAG, MFT_REGISTER_TYPE_INFO,
};
use windows::Win32::System::Com::CoTaskMemFree;
use windows::Win32::System::LibraryLoader::{
    GetProcAddress, LOAD_LIBRARY_SEARCH_SYSTEM32, LoadLibraryExW,
};
use windows::core::{GUID, HRESULT, PCSTR, s, w};

use super::mft::error;
use crate::error::EncoderError;

/// What `GetProcAddress` gives before it gets its own type.
type Found = unsafe extern "system" fn() -> isize;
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
    enumerate: Enumerate,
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
            startup: transmute::<Found, Startup>(function(s!("MFStartup"))?),
            enumerate: transmute::<Found, Enumerate>(function(s!("MFTEnumEx"))?),
            media_type: transmute::<Found, Create<IMFMediaType>>(function(s!(
                "MFCreateMediaType"
            ))?),
            sample: transmute::<Found, Create<IMFSample>>(function(s!("MFCreateSample"))?),
            buffer: transmute::<Found, CreateBuffer>(function(s!("MFCreateMemoryBuffer"))?),
            device_manager: transmute::<Found, CreateManager>(function(s!(
                "MFCreateDXGIDeviceManager"
            ))?),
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
    /// The encoders of video that `flags` asks for, from `input` to `output`, the best first.
    pub(super) fn encoders(
        &self,
        flags: MFT_ENUM_FLAG,
        input: &MFT_REGISTER_TYPE_INFO,
        output: &MFT_REGISTER_TYPE_INFO,
    ) -> Result<Vec<IMFActivate>, EncoderError> {
        let mut list: *mut Option<IMFActivate> = std::ptr::null_mut();
        let mut count = 0u32;
        // SAFETY: MFTEnumEx fills `list` with `count` activation objects it allocated with CoTaskMemAlloc; each is
        // taken out of the array (ownership moves to Rust, released when dropped) and the array freed after.
        unsafe {
            (self.enumerate)(
                MFT_CATEGORY_VIDEO_ENCODER,
                flags.0 as u32,
                input,
                output,
                std::ptr::from_mut(&mut list).cast(),
                &mut count,
            )
            .ok()
            .map_err(|e| error("MFTEnumEx", e))?;
            let found = (0..count as usize)
                .filter_map(|i| (*list.add(i)).take())
                .collect();
            CoTaskMemFree(Some(list.cast_const().cast()));
            Ok(found)
        }
    }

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
