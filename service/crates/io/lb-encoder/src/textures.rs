//! The GPU textures of a frame ring (`lfr` 1.1, `docs/reference/frames.md` "Texture"): the textures `<ring>-t<i>` and the fence
//! `<ring>-f` the engine shares by name, opened on a device of the ring's adapter. The encoder reads frames here
//! without a copy through the CPU; checks read pixels back.

use std::time::Duration;

use windows::Wdk::Foundation::OBJECT_ATTRIBUTES;
use windows::Wdk::Graphics::Direct3D::{
    D3DKMT_OPENSYNCOBJECTNTHANDLEFROMNAME, D3DKMTOpenSyncObjectNtHandleFromName,
};
use windows::Win32::Foundation::{
    CloseHandle, GENERIC_ALL, HANDLE, HMODULE, LUID, OBJ_CASE_INSENSITIVE, UNICODE_STRING,
    WAIT_OBJECT_0,
};
use windows::Win32::Graphics::Direct3D::D3D_DRIVER_TYPE_UNKNOWN;
use windows::Win32::Graphics::Direct3D11::{
    D3D11_CPU_ACCESS_READ, D3D11_CREATE_DEVICE_FLAG, D3D11_MAP_READ, D3D11_MAPPED_SUBRESOURCE,
    D3D11_SDK_VERSION, D3D11_TEXTURE2D_DESC, D3D11_USAGE_STAGING, D3D11CreateDevice, ID3D11Device,
    ID3D11Device1, ID3D11Device5, ID3D11DeviceContext, ID3D11DeviceContext4, ID3D11Fence,
    ID3D11Texture2D,
};
use windows::Win32::Graphics::Dxgi::{
    CreateDXGIFactory1, DXGI_SHARED_RESOURCE_READ, IDXGIAdapter, IDXGIFactory4,
};
use windows::Win32::System::RemoteDesktop::ProcessIdToSessionId;
use windows::Win32::System::Threading::{CreateEventW, GetCurrentProcessId, WaitForSingleObject};
use windows::core::{HSTRING, Interface, PWSTR};

/// The textures and the fence of one ring, opened on a D3D11 device of their adapter.
pub struct SharedTextures {
    device: ID3D11Device,
    context: ID3D11DeviceContext4,
    textures: Vec<ID3D11Texture2D>,
    fence: ID3D11Fence,
    event: HANDLE,
}

impl std::fmt::Debug for SharedTextures {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SharedTextures")
            .field("textures", &self.textures.len())
            .finish()
    }
}

fn error(what: &str, error: windows::core::Error) -> String {
    format!("{what}: {error}")
}

/// The kernel path of a named object of this session (`Local\x`) or the global namespace.
fn object_path(name: &str) -> Result<String, String> {
    let Some(local) = name.strip_prefix("Local\\") else {
        let global = name.strip_prefix("Global\\").unwrap_or(name);
        return Ok(format!(r"\BaseNamedObjects\{global}"));
    };
    let mut session = 0u32;
    // SAFETY: writes one u32.
    unsafe { ProcessIdToSessionId(GetCurrentProcessId(), &mut session) }
        .map_err(|e| error("session", e))?;
    Ok(if session == 0 {
        format!(r"\BaseNamedObjects\{local}")
    } else {
        format!(r"\Sessions\{session}\BaseNamedObjects\{local}")
    })
}

/// Opens a named shared fence as an NT handle (D3D11 opens fences by handle only), as D3D12's
/// `OpenSharedHandleByName` does, without a D3D12 device.
fn open_named_fence(name: &str) -> Result<HANDLE, String> {
    let mut wide: Vec<u16> = object_path(name)?.encode_utf16().collect();
    let bytes = (wide.len() * 2) as u16;
    let unicode = UNICODE_STRING {
        Length: bytes,
        MaximumLength: bytes,
        Buffer: PWSTR(wide.as_mut_ptr()),
    };
    let mut attributes = OBJECT_ATTRIBUTES {
        Length: size_of::<OBJECT_ATTRIBUTES>() as u32,
        ObjectName: &unicode,
        Attributes: OBJ_CASE_INSENSITIVE,
        ..Default::default()
    };
    let mut open = D3DKMT_OPENSYNCOBJECTNTHANDLEFROMNAME {
        dwDesiredAccess: GENERIC_ALL.0,
        pObjAttrib: &mut attributes,
        hNtHandle: HANDLE::default(),
    };
    // SAFETY: the name buffer and the attributes outlive the call; the handle comes back to us.
    let status = unsafe { D3DKMTOpenSyncObjectNtHandleFromName(&mut open) };
    if status.is_err() {
        return Err(format!("shared fence {name}: NTSTATUS {:#x}", status.0));
    }
    Ok(open.hNtHandle)
}

fn device_on(luid: u64) -> Result<ID3D11Device, String> {
    // SAFETY: plain COM calls; out-parameters are locals that outlive the calls.
    unsafe {
        let factory: IDXGIFactory4 = CreateDXGIFactory1().map_err(|e| error("DXGI", e))?;
        let adapter: IDXGIAdapter = factory
            .EnumAdapterByLuid(LUID {
                LowPart: luid as u32,
                HighPart: (luid >> 32) as i32,
            })
            .map_err(|e| error("adapter of the textures", e))?;
        let mut device = None;
        D3D11CreateDevice(
            &adapter,
            D3D_DRIVER_TYPE_UNKNOWN,
            HMODULE::default(),
            D3D11_CREATE_DEVICE_FLAG(0),
            None,
            D3D11_SDK_VERSION,
            Some(&mut device),
            None,
            None,
        )
        .map_err(|e| error("Direct3D 11", e))?;
        device.ok_or_else(|| "Direct3D 11: no device".to_string())
    }
}

impl SharedTextures {
    /// Opens `count` textures and the fence of `ring` on a new device of adapter `luid`.
    pub fn open(ring: &str, luid: u64, count: u32) -> Result<SharedTextures, String> {
        let device = device_on(luid)?;
        // SAFETY: plain COM calls on interfaces we hold; the fence's named handle is closed once the D3D11 fence
        // holds its own reference; the event handle is ours until drop.
        unsafe {
            let device1: ID3D11Device1 = device.cast().map_err(|e| error("Direct3D 11.1", e))?;
            let device5: ID3D11Device5 = device.cast().map_err(|e| error("Direct3D 11.4", e))?;
            let mut textures = Vec::new();
            for index in 0..count {
                let name = HSTRING::from(format!("{ring}-t{index}"));
                let texture: ID3D11Texture2D = device1
                    .OpenSharedResourceByName(&name, DXGI_SHARED_RESOURCE_READ.0)
                    .map_err(|e| error("shared texture", e))?;
                textures.push(texture);
            }
            let handle = open_named_fence(&format!("{ring}-f"))?;
            let mut fence: Option<ID3D11Fence> = None;
            let opened = device5.OpenSharedFence(handle, &mut fence);
            let _ = CloseHandle(handle);
            opened.map_err(|e| error("shared fence", e))?;
            let fence = fence.ok_or("shared fence: none")?;
            let context: ID3D11DeviceContext4 = device
                .GetImmediateContext()
                .and_then(|context: ID3D11DeviceContext| context.cast())
                .map_err(|e| error("Direct3D 11.4", e))?;
            let event = CreateEventW(None, false, false, None).map_err(|e| error("event", e))?;
            Ok(SharedTextures {
                device,
                context,
                textures,
                fence,
                event,
            })
        }
    }

    /// The device the textures are open on: what draws them must use it.
    pub fn device(&self) -> &ID3D11Device {
        &self.device
    }

    /// Texture `index` (a frame's `texture` - 1).
    pub fn texture(&self, index: usize) -> Option<&ID3D11Texture2D> {
        self.textures.get(index)
    }

    /// Makes the device's later GPU work wait until the ring's fence reaches `value`, without blocking the caller.
    pub fn queue_wait(&self, value: u64) -> Result<(), String> {
        // SAFETY: a COM call on the context and the fence we hold.
        unsafe { self.context.Wait(&self.fence, value) }.map_err(|e| error("fence wait", e))
    }

    /// Waits on the CPU until the ring's fence reaches `value` (the frame is complete in its texture).
    pub fn wait(&self, value: u64, timeout: Duration) -> bool {
        // SAFETY: the event belongs to this object; the fence signals it once.
        unsafe {
            if self.fence.SetEventOnCompletion(value, self.event).is_err() {
                return false;
            }
            WaitForSingleObject(self.event, timeout.as_millis() as u32) == WAIT_OBJECT_0
        }
    }

    /// The pixels (BGRA, rows packed) of texture `index` once the fence reaches `value`: width, height, bytes.
    pub fn read(&self, index: usize, value: u64) -> Result<(u32, u32, Vec<u8>), String> {
        let texture = self.textures.get(index).ok_or("no such texture")?;
        // SAFETY: COM calls on interfaces we hold; the mapped rows are read within the mapping's size.
        unsafe {
            let mut desc = D3D11_TEXTURE2D_DESC::default();
            texture.GetDesc(&mut desc);
            let staging_desc = D3D11_TEXTURE2D_DESC {
                Usage: D3D11_USAGE_STAGING,
                BindFlags: 0,
                CPUAccessFlags: D3D11_CPU_ACCESS_READ.0 as u32,
                MiscFlags: 0,
                ..desc
            };
            let mut staging = None;
            self.device
                .CreateTexture2D(&staging_desc, None, Some(&mut staging))
                .map_err(|e| error("staging texture", e))?;
            let staging = staging.ok_or("staging texture: none")?;
            self.context
                .Wait(&self.fence, value)
                .map_err(|e| error("fence wait", e))?;
            self.context.CopyResource(&staging, texture);
            let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
            self.context
                .Map(&staging, 0, D3D11_MAP_READ, 0, Some(&mut mapped))
                .map_err(|e| error("map", e))?;
            let row = desc.Width as usize * 4;
            let mut pixels = Vec::with_capacity(row * desc.Height as usize);
            for line in 0..desc.Height as usize {
                let start = (mapped.pData as *const u8).add(line * mapped.RowPitch as usize);
                pixels.extend_from_slice(std::slice::from_raw_parts(start, row));
            }
            self.context.Unmap(&staging, 0);
            Ok((desc.Width, desc.Height, pixels))
        }
    }
}

impl Drop for SharedTextures {
    fn drop(&mut self) {
        // SAFETY: the event was created by `open` and is closed once.
        let _ = unsafe { CloseHandle(self.event) };
    }
}
