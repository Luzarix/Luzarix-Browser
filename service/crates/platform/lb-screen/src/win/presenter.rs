//! Direct3D 11 presenter of one screen window: a frame's BGRA pixels go into the swap chain's back buffer (one upload
//! by the driver, no copy on the CPU side) and DXGI stretches the buffer to the window. Flip model, frame latency 1,
//! no vsync wait: the newest frame reaches the next desktop composition.

use std::ffi::c_void;

use windows::Win32::Foundation::{HMODULE, HWND};
use windows::Win32::Graphics::Direct3D::{
    D3D_DRIVER_TYPE, D3D_DRIVER_TYPE_HARDWARE, D3D_DRIVER_TYPE_WARP, D3D_FEATURE_LEVEL,
    D3D_FEATURE_LEVEL_10_0, D3D_FEATURE_LEVEL_10_1, D3D_FEATURE_LEVEL_11_0,
};
use windows::Win32::Graphics::Direct3D11::{
    D3D11_CREATE_DEVICE_BGRA_SUPPORT, D3D11_SDK_VERSION, D3D11_TEXTURE2D_DESC, D3D11CreateDevice,
    ID3D11Device, ID3D11DeviceContext, ID3D11Texture2D,
};
use windows::Win32::Graphics::Dxgi::Common::{
    DXGI_ALPHA_MODE_IGNORE, DXGI_FORMAT_B8G8R8A8_UNORM, DXGI_SAMPLE_DESC,
};
use windows::Win32::Graphics::Dxgi::{
    DXGI_MWA_NO_ALT_ENTER, DXGI_PRESENT, DXGI_SCALING_STRETCH, DXGI_SWAP_CHAIN_DESC1,
    DXGI_SWAP_CHAIN_FLAG, DXGI_SWAP_EFFECT_FLIP_DISCARD, DXGI_USAGE_RENDER_TARGET_OUTPUT,
    IDXGIAdapter, IDXGIDevice1, IDXGIFactory2, IDXGISwapChain1,
};
use windows::core::{Interface, Result};

/// Draws frames into one window; lives on the thread that renders.
pub struct Presenter {
    hwnd: HWND,
    device: ID3D11Device,
    context: ID3D11DeviceContext,
    factory: IDXGIFactory2,
    swap_chain: Option<IDXGISwapChain1>,
    size: (u32, u32),
}

impl Presenter {
    /// A presenter for the window `hwnd` (a hardware device, or WARP without a usable GPU).
    pub fn new(hwnd: isize) -> std::result::Result<Presenter, String> {
        let (device, _) = create_device(D3D_DRIVER_TYPE_HARDWARE)
            .or_else(|_| create_device(D3D_DRIVER_TYPE_WARP))
            .map_err(|error| error.to_string())?;
        Presenter::with_device(hwnd, &device)
    }

    /// A presenter drawing with `device`, the one that holds the textures given to [`Presenter::present_texture`].
    pub fn with_device(
        hwnd: isize,
        device: &ID3D11Device,
    ) -> std::result::Result<Presenter, String> {
        let hwnd = HWND(hwnd as *mut c_void);
        let device = device.clone();
        // SAFETY: a plain query of the device's immediate context.
        let context = unsafe { device.GetImmediateContext() }.map_err(|error| error.to_string())?;
        let dxgi: IDXGIDevice1 = device.cast().map_err(|error| error.to_string())?;
        // SAFETY: plain COM calls on interfaces we own.
        let factory: IDXGIFactory2 = unsafe {
            dxgi.SetMaximumFrameLatency(1)
                .map_err(|error| error.to_string())?;
            let adapter: IDXGIAdapter = dxgi.GetAdapter().map_err(|error| error.to_string())?;
            adapter.GetParent().map_err(|error| error.to_string())?
        };
        Ok(Presenter {
            hwnd,
            device,
            context,
            factory,
            swap_chain: None,
            size: (0, 0),
        })
    }

    /// Uploads one frame (`height` rows of `stride` bytes, BGRX) and presents it.
    pub fn present(
        &mut self,
        pixels: &[u8],
        width: u32,
        height: u32,
        stride: u32,
    ) -> std::result::Result<(), String> {
        let needed = stride as usize * height as usize;
        if width == 0 || height == 0 || stride < width * 4 || pixels.len() < needed {
            return Err(format!(
                "{width}x{height} frame of stride {stride} in {} bytes",
                pixels.len()
            ));
        }
        let swap_chain = self
            .swap_chain_for(width, height)
            .map_err(|error| error.to_string())?;
        // SAFETY: buffer 0 of a flip-model swap chain is its current back buffer; `pixels` holds `stride × height`
        // bytes (checked above) and UpdateSubresource copies them before returning.
        unsafe {
            let back: ID3D11Texture2D =
                swap_chain.GetBuffer(0).map_err(|error| error.to_string())?;
            self.context.UpdateSubresource(
                &back,
                0,
                None,
                pixels.as_ptr().cast::<c_void>(),
                stride,
                0,
            );
            swap_chain
                .Present(0, DXGI_PRESENT(0))
                .ok()
                .map_err(|error| error.to_string())
        }
    }

    /// Copies `texture` (B8G8R8A8, on this presenter's device) into the window and presents it.
    pub fn present_texture(
        &mut self,
        texture: &ID3D11Texture2D,
    ) -> std::result::Result<(), String> {
        let mut desc = D3D11_TEXTURE2D_DESC::default();
        // SAFETY: fills the description of a texture we hold.
        unsafe { texture.GetDesc(&mut desc) };
        if desc.Format != DXGI_FORMAT_B8G8R8A8_UNORM {
            return Err(format!("texture format {}", desc.Format.0));
        }
        let swap_chain = self
            .swap_chain_for(desc.Width, desc.Height)
            .map_err(|error| error.to_string())?;
        // SAFETY: the back buffer and `texture` have the same size and format, both on this context's device.
        unsafe {
            let back: ID3D11Texture2D =
                swap_chain.GetBuffer(0).map_err(|error| error.to_string())?;
            self.context.CopyResource(&back, texture);
            swap_chain
                .Present(0, DXGI_PRESENT(0))
                .ok()
                .map_err(|error| error.to_string())
        }
    }

    fn swap_chain_for(&mut self, width: u32, height: u32) -> Result<IDXGISwapChain1> {
        if let Some(swap_chain) = &self.swap_chain {
            if self.size != (width, height) {
                // SAFETY: no back buffer reference is held between frames.
                unsafe {
                    swap_chain.ResizeBuffers(
                        2,
                        width,
                        height,
                        DXGI_FORMAT_B8G8R8A8_UNORM,
                        DXGI_SWAP_CHAIN_FLAG(0),
                    )?;
                }
                self.size = (width, height);
            }
            return Ok(swap_chain.clone());
        }
        let desc = DXGI_SWAP_CHAIN_DESC1 {
            Width: width,
            Height: height,
            Format: DXGI_FORMAT_B8G8R8A8_UNORM,
            Stereo: false.into(),
            SampleDesc: DXGI_SAMPLE_DESC {
                Count: 1,
                Quality: 0,
            },
            BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT,
            BufferCount: 2,
            Scaling: DXGI_SCALING_STRETCH,
            SwapEffect: DXGI_SWAP_EFFECT_FLIP_DISCARD,
            AlphaMode: DXGI_ALPHA_MODE_IGNORE,
            Flags: 0,
        };
        // SAFETY: `hwnd` is the screen window, alive until the render thread has stopped (its owner's contract).
        let swap_chain = unsafe {
            let swap_chain =
                self.factory
                    .CreateSwapChainForHwnd(&self.device, self.hwnd, &desc, None, None)?;
            self.factory
                .MakeWindowAssociation(self.hwnd, DXGI_MWA_NO_ALT_ENTER)?;
            swap_chain
        };
        self.swap_chain = Some(swap_chain.clone());
        self.size = (width, height);
        Ok(swap_chain)
    }
}

impl std::fmt::Debug for Presenter {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Presenter")
            .field("size", &self.size)
            .finish_non_exhaustive()
    }
}

impl Drop for Presenter {
    fn drop(&mut self) {
        self.swap_chain = None;
        // SAFETY: plain calls on our own context; the released swap chain is destroyed now, not later.
        unsafe {
            self.context.ClearState();
            self.context.Flush();
        }
    }
}

fn create_device(driver: D3D_DRIVER_TYPE) -> Result<(ID3D11Device, ID3D11DeviceContext)> {
    let levels: [D3D_FEATURE_LEVEL; 3] = [
        D3D_FEATURE_LEVEL_11_0,
        D3D_FEATURE_LEVEL_10_1,
        D3D_FEATURE_LEVEL_10_0,
    ];
    let mut device = None;
    let mut context = None;
    // SAFETY: out-parameters are valid; the default adapter, no software module.
    unsafe {
        D3D11CreateDevice(
            None::<&IDXGIAdapter>,
            driver,
            HMODULE::default(),
            D3D11_CREATE_DEVICE_BGRA_SUPPORT,
            Some(&levels),
            D3D11_SDK_VERSION,
            Some(&mut device),
            None,
            Some(&mut context),
        )?;
    }
    match (device, context) {
        (Some(device), Some(context)) => Ok((device, context)),
        _ => Err(windows::core::Error::from_thread()),
    }
}
