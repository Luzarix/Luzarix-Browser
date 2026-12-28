// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_CAPTURE_WIN_NAMED_FRAME_RING_H_
#define LUZARIX_BROWSER_CAPTURE_WIN_NAMED_FRAME_RING_H_

#include <windows.h>

#include <array>
#include <cstdint>
#include <memory>
#include <optional>
#include <string>

#include "base/time/time.h"
#include "base/win/scoped_handle.h"
#include "luzarix/core/frames/ring_writer.h"

namespace luzarix::capture {

// A frame ring this process writes (docs/reference/frames.md): a named file mapping in
// the session namespace, the core writer over it, and the events of the
// registered consumers, woken after every frame.
class NamedFrameRing {
 public:
  // Creates the ring |name| (Local\...) for frames of |width| x |height|;
  // null when the mapping cannot be made or a smaller one of that name is
  // open.
  static std::unique_ptr<NamedFrameRing> Create(const std::wstring& name,
                                                uint32_t width,
                                                uint32_t height);
  NamedFrameRing(const NamedFrameRing&) = delete;
  NamedFrameRing& operator=(const NamedFrameRing&) = delete;
  // Marks the ring closed and wakes the consumers, so they reopen by name.
  ~NamedFrameRing();

  // Publishes a frame stamped |time_us| (ring clock); returns its number (0:
  // the pixels do not fill the frame).
  uint64_t Publish(const core::frames::FrameIn& frame, uint64_t time_us);

  // lfr 1.1: frames also come in |count| shared textures on |adapter_luid|.
  void EnableTextures(uint64_t adapter_luid,
                      uint32_t dxgi_format,
                      uint32_t count) {
    writer_->EnableTextures(adapter_luid, dxgi_format, count);
  }

  // Whether a consumer that needs pixels is registered.
  bool HasPixelConsumer() const;

  const std::wstring& name() const { return name_; }
  uint32_t width() const { return writer_->width(); }
  uint32_t height() const { return writer_->height(); }

  // Microseconds of QueryPerformanceCounter: the clock of lfr/1 time stamps.
  static uint64_t MonotonicMicroseconds();
  // |time| on the ring clock: base::TimeTicks counts QPC microseconds when it
  // is high-resolution; otherwise the current ring time.
  static uint64_t ToRingClock(base::TimeTicks time);

 private:
  NamedFrameRing(std::wstring name,
                 base::win::ScopedHandle mapping,
                 void* view,
                 size_t size,
                 uint32_t width,
                 uint32_t height);
  void WakeConsumers();

  const std::wstring name_;
  base::win::ScopedHandle mapping_;
  void* const view_;
  std::optional<core::frames::RingWriter> writer_;
  // The event of consumer k and the entry it was opened for.
  std::array<base::win::ScopedHandle, 8> events_;
  std::array<uint64_t, 8> event_owners_{};
};

}  // namespace luzarix::capture

#endif  // LUZARIX_BROWSER_CAPTURE_WIN_NAMED_FRAME_RING_H_
