// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/capture/win/shared_textures.h"

#include <dxgi1_2.h>

#include "base/logging.h"
#include "base/strings/string_number_conversions.h"

namespace luzarix::capture {

namespace {

using Microsoft::WRL::ComPtr;

}  // namespace

// static
std::unique_ptr<SharedTextures> SharedTextures::Create(const std::wstring& ring,
                                                       uint32_t width,
                                                       uint32_t height,
                                                       uint32_t count) {
  std::unique_ptr<SharedTextures> textures(new SharedTextures());
  if (!textures->Init(ring, width, height, count)) {
    return nullptr;
  }
  return textures;
}

SharedTextures::~SharedTextures() = default;

bool SharedTextures::Init(const std::wstring& ring,
                          uint32_t width,
                          uint32_t height,
                          uint32_t count) {
  ComPtr<ID3D11Device> device;
  HRESULT hr =
      ::D3D11CreateDevice(nullptr, D3D_DRIVER_TYPE_HARDWARE, nullptr,
                          D3D11_CREATE_DEVICE_BGRA_SUPPORT, nullptr, 0,
                          D3D11_SDK_VERSION, &device, nullptr, nullptr);
  ComPtr<ID3D11DeviceContext> context;
  if (FAILED(hr) || FAILED(device.As(&device_))) {
    LOG(ERROR) << "luzarix textures: no D3D11.4 device, hr " << hr;
    return false;
  }
  device->GetImmediateContext(&context);
  ComPtr<IDXGIDevice> dxgi;
  ComPtr<IDXGIAdapter> adapter;
  DXGI_ADAPTER_DESC desc = {};
  if (FAILED(context.As(&context_)) || FAILED(device.As(&dxgi)) ||
      FAILED(dxgi->GetAdapter(&adapter)) || FAILED(adapter->GetDesc(&desc))) {
    return false;
  }
  adapter_luid_ = uint64_t{desc.AdapterLuid.LowPart} |
                  uint64_t{static_cast<uint32_t>(desc.AdapterLuid.HighPart)}
                      << 32;
  height_ = height;

  D3D11_TEXTURE2D_DESC texture_desc = {};
  texture_desc.Width = width;
  texture_desc.Height = height;
  texture_desc.MipLevels = 1;
  texture_desc.ArraySize = 1;
  texture_desc.Format = DXGI_FORMAT_B8G8R8A8_UNORM;
  texture_desc.SampleDesc.Count = 1;
  texture_desc.Usage = D3D11_USAGE_DEFAULT;
  texture_desc.BindFlags =
      D3D11_BIND_SHADER_RESOURCE | D3D11_BIND_RENDER_TARGET;
  texture_desc.MiscFlags =
      D3D11_RESOURCE_MISC_SHARED | D3D11_RESOURCE_MISC_SHARED_NTHANDLE;
  for (uint32_t index = 0; index < count; ++index) {
    ComPtr<ID3D11Texture2D> texture;
    ComPtr<IDXGIResource1> resource;
    HANDLE handle = nullptr;
    const std::wstring name = ring + L"-t" + base::NumberToWString(index);
    if (FAILED(device_->CreateTexture2D(&texture_desc, nullptr, &texture)) ||
        FAILED(texture.As(&resource)) ||
        FAILED(resource->CreateSharedHandle(
            nullptr, DXGI_SHARED_RESOURCE_READ | DXGI_SHARED_RESOURCE_WRITE,
            name.c_str(), &handle))) {
      LOG(ERROR) << "luzarix textures: cannot share texture " << index;
      return false;
    }
    textures_.push_back(texture);
    handles_.emplace_back(handle);
  }

  HANDLE fence_handle = nullptr;
  const std::wstring fence_name = ring + L"-f";
  if (FAILED(device_->CreateFence(0, D3D11_FENCE_FLAG_SHARED,
                                  IID_PPV_ARGS(&fence_))) ||
      FAILED(fence_->CreateSharedHandle(nullptr, GENERIC_ALL,
                                        fence_name.c_str(), &fence_handle))) {
    LOG(ERROR) << "luzarix textures: cannot share the fence";
    return false;
  }
  handles_.emplace_back(fence_handle);
  return true;
}

uint64_t SharedTextures::Upload(uint32_t index,
                                base::span<const uint8_t> pixels,
                                uint32_t stride) {
  if (index >= textures_.size() || pixels.size() < size_t{stride} * height_) {
    return 0;
  }
  context_->UpdateSubresource(textures_[index].Get(), 0, nullptr, pixels.data(),
                              stride, 0);
  context_->Signal(fence_.Get(), ++fence_value_);
  context_->Flush();
  return fence_value_;
}

}  // namespace luzarix::capture
