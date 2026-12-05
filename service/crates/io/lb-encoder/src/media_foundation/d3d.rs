//! A Direct3D 11 device for a hardware encoder: given a DXGI device manager, the MFT uploads and encodes on the GPU
//! instead of its slow system-memory path (NVIDIA: 1080p frames stalled up to 70 ms without one).

use windows::Win32::Foundation::HMODULE;
use windows::Win32::Graphics::Direct3D::D3D_DRIVER_TYPE_HARDWARE;
use windows::Win32::Graphics::Direct3D10::ID3D10Multithread;
use windows::Win32::Graphics::Direct3D11::{
    D3D11_CREATE_DEVICE_BGRA_SUPPORT, D3D11_CREATE_DEVICE_VIDEO_SUPPORT, D3D11_SDK_VERSION,
    D3D11CreateDevice,
};
use windows::Win32::Media::MediaFoundation::{IMFDXGIDeviceManager, MFCreateDXGIDeviceManager};
use windows::core::Interface;

use super::mft::error;
use crate::error::EncoderError;

/// A device manager over a new video-capable device of the default adapter.
pub(super) fn device_manager() -> Result<IMFDXGIDeviceManager, EncoderError> {
    // SAFETY: plain COM calls; out-parameters are locals that outlive the calls.
    unsafe {
        let mut device = None;
        D3D11CreateDevice(
            None,
            D3D_DRIVER_TYPE_HARDWARE,
            HMODULE::default(),
            D3D11_CREATE_DEVICE_VIDEO_SUPPORT | D3D11_CREATE_DEVICE_BGRA_SUPPORT,
            None,
            D3D11_SDK_VERSION,
            Some(&mut device),
            None,
            None,
        )
        .map_err(|e| error("Direct3D 11", e))?;
        let device = device.ok_or_else(|| EncoderError::Media("Direct3D 11: no device".into()))?;
        // The encoder uses the device from its own threads.
        if let Ok(multithread) = device.cast::<ID3D10Multithread>() {
            let _ = multithread.SetMultithreadProtected(true);
        }
        let mut token = 0u32;
        let mut manager = None;
        MFCreateDXGIDeviceManager(&mut token, &mut manager)
            .map_err(|e| error("MFCreateDXGIDeviceManager", e))?;
        let manager =
            manager.ok_or_else(|| EncoderError::Media("no DXGI device manager".into()))?;
        manager
            .ResetDevice(&device, token)
            .map_err(|e| error("ResetDevice", e))?;
        Ok(manager)
    }
}
