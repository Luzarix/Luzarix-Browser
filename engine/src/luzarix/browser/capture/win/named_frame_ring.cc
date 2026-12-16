// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/capture/win/named_frame_ring.h"

#include <span>
#include <utility>

#include "base/compiler_specific.h"
#include "base/strings/string_number_conversions.h"
#include "base/time/time.h"
#include "luzarix/core/frames/ring_layout.h"

namespace luzarix::capture {

namespace {

using core::frames::kConsumerTextures;

}  // namespace

// static
std::unique_ptr<NamedFrameRing> NamedFrameRing::Create(const std::wstring& name,
                                                       uint32_t width,
                                                       uint32_t height) {
  if (width == 0 || height == 0) {
    return nullptr;
  }
  const size_t size = core::frames::RingWriter::RingSize(width, height);
  const ULARGE_INTEGER bytes{.QuadPart = size};
  base::win::ScopedHandle mapping(
      ::CreateFileMappingW(INVALID_HANDLE_VALUE, nullptr, PAGE_READWRITE,
                           bytes.HighPart, bytes.LowPart, name.c_str()));
  if (!mapping.is_valid()) {
    return nullptr;
  }
  void* view = ::MapViewOfFile(mapping.get(), FILE_MAP_ALL_ACCESS, 0, 0, size);
  if (!view) {
    return nullptr;
  }
  MEMORY_BASIC_INFORMATION info = {};
  if (!::VirtualQuery(view, &info, sizeof(info)) || info.RegionSize < size) {
    // A smaller ring of this name is still open in another process.
    ::UnmapViewOfFile(view);
    return nullptr;
  }
  return std::unique_ptr<NamedFrameRing>(
      new NamedFrameRing(name, std::move(mapping), view, size, width, height));
}

NamedFrameRing::NamedFrameRing(std::wstring name,
                               base::win::ScopedHandle mapping,
                               void* view,
                               size_t size,
                               uint32_t width,
                               uint32_t height)
    : name_(std::move(name)), mapping_(std::move(mapping)), view_(view) {
  // SAFETY: MapViewOfFile mapped |size| bytes at |view| (checked in Create()),
  // and the view lives until this object is destroyed.
  std::span<uint8_t> memory =
      UNSAFE_BUFFERS(std::span(static_cast<uint8_t*>(view), size));
  writer_.emplace(memory, width, height, ::GetCurrentProcessId());
}

NamedFrameRing::~NamedFrameRing() {
  writer_->Close();
  WakeConsumers();
  writer_.reset();
  ::UnmapViewOfFile(view_);
}

uint64_t NamedFrameRing::Publish(const core::frames::FrameIn& frame,
                                 uint64_t time_us) {
  const uint64_t number = writer_->Publish(frame, time_us);
  if (number) {
    WakeConsumers();
  }
  return number;
}

bool NamedFrameRing::HasPixelConsumer() const {
  for (uint64_t entry : writer_->Consumers()) {
    if (entry != 0 && !(entry & kConsumerTextures)) {
      return true;
    }
  }
  return false;
}

void NamedFrameRing::WakeConsumers() {
  const std::array<uint64_t, 8> consumers = writer_->Consumers();
  for (size_t index = 0; index < consumers.size(); ++index) {
    const uint64_t entry = consumers[index];
    if (entry == 0) {
      events_[index].Close();
      event_owners_[index] = 0;
      continue;
    }
    if (event_owners_[index] != entry || !events_[index].is_valid()) {
      // The consumer creates its event before it registers.
      const std::wstring event_name =
          name_ + L"-c" + base::NumberToWString(index);
      events_[index].Set(
          ::OpenEventW(EVENT_MODIFY_STATE, FALSE, event_name.c_str()));
      event_owners_[index] = entry;
    }
    if (events_[index].is_valid()) {
      ::SetEvent(events_[index].get());
    }
  }
}

// static
uint64_t NamedFrameRing::MonotonicMicroseconds() {
  LARGE_INTEGER counter = {};
  LARGE_INTEGER frequency = {};
  ::QueryPerformanceCounter(&counter);
  ::QueryPerformanceFrequency(&frequency);
  const uint64_t ticks = static_cast<uint64_t>(counter.QuadPart);
  const uint64_t per_second = static_cast<uint64_t>(frequency.QuadPart);
  // Split so the multiplication cannot overflow: equals ticks * 1e6 / freq.
  return ticks / per_second * 1'000'000 +
         ticks % per_second * 1'000'000 / per_second;
}

// static
uint64_t NamedFrameRing::ToRingClock(base::TimeTicks time) {
  if (!base::TimeTicks::IsHighResolution()) {
    return MonotonicMicroseconds();
  }
  return static_cast<uint64_t>((time - base::TimeTicks()).InMicroseconds());
}

}  // namespace luzarix::capture
