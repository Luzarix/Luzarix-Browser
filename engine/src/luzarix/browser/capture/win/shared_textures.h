// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_CAPTURE_WIN_SHARED_TEXTURES_H_
#define LUZARIX_BROWSER_CAPTURE_WIN_SHARED_TEXTURES_H_

#include <d3d11_4.h>
#include <wrl/client.h>

#include <cstdint>
#include <memory>
#include <string>
#include <vector>

#include "base/containers/span.h"
#include "base/win/scoped_handle.h"

namespace luzarix::capture {

// The GPU textures of a frame ring (lfr 1.1, docs/reference/frames.md "Texture"):
// B8G8R8A8 textures shared by name (<ring>-t<i>) and one shared fence
// (<ring>-f), created by the browser process on the default adapter. A frame is
// uploaded into a texture and the fence signalled with the value the frame is
// complete at; consumers open everything by name and wait on the GPU.
class SharedTextures {
 public:
  static constexpr uint32_t kDxgiFormat = DXGI_FORMAT_B8G8R8A8_UNORM;

  // Null when the device, a texture or the fence cannot be made.
  static std::unique_ptr<SharedTextures> Create(const std::wstring& ring,
                                                uint32_t width,
                                                uint32_t height,
                                                uint32_t count);
  SharedTextures(const SharedTextures&) = delete;
  SharedTextures& operator=(const SharedTextures&) = delete;
  ~SharedTextures();

  // Uploads |height| rows of |stride| bytes (BGRA) into texture |index|;
  // returns the fence value the texture holds the frame at.
  uint64_t Upload(uint32_t index,
                  base::span<const uint8_t> pixels,
                  uint32_t stride);

  // The adapter's LUID as lfr 1.1 stores it: low part | high part << 32.
  uint64_t adapter_luid() const { return adapter_luid_; }
  uint32_t count() const { return static_cast<uint32_t>(textures_.size()); }

 private:
  SharedTextures() = default;
  bool Init(const std::wstring& ring,
            uint32_t width,
            uint32_t height,
            uint32_t count);

  Microsoft::WRL::ComPtr<ID3D11Device5> device_;
  Microsoft::WRL::ComPtr<ID3D11DeviceContext4> context_;
  std::vector<Microsoft::WRL::ComPtr<ID3D11Texture2D>> textures_;
  // The named objects live while a handle is open.
  std::vector<base::win::ScopedHandle> handles_;
  Microsoft::WRL::ComPtr<ID3D11Fence> fence_;
  uint64_t fence_value_ = 0;
  uint64_t adapter_luid_ = 0;
  uint32_t height_ = 0;
};

}  // namespace luzarix::capture

#endif  // LUZARIX_BROWSER_CAPTURE_WIN_SHARED_TEXTURES_H_
