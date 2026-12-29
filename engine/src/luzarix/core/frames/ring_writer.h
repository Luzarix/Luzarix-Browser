// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_CORE_FRAMES_RING_WRITER_H_
#define LUZARIX_CORE_FRAMES_RING_WRITER_H_

#include <array>
#include <cstddef>
#include <cstdint>
#include <optional>
#include <span>

namespace luzarix::core::frames {

// A rectangle in frame pixels.
struct FrameRect {
  uint32_t x = 0;
  uint32_t y = 0;
  uint32_t width = 0;
  uint32_t height = 0;

  // The smallest rectangle holding both.
  FrameRect Union(const FrameRect& other) const;
};

// One frame to publish: |height| rows of |stride| bytes, BGRX.
struct FrameIn {
  std::span<const uint8_t> pixels;
  uint32_t stride = 0;
  // Device pixel ratio x 1000.
  uint32_t dpr_milli = 1000;
  // The page's viewport inside the frame.
  FrameRect content;
  // Changed rectangles; empty = the whole frame. More than 8 are merged into
  // their bounding box.
  std::span<const FrameRect> damage;
  // lfr 1.1: the shared texture holding the frame (0-based) and the fence
  // value it is complete at; no texture when unset. With a texture, empty
  // |pixels| publish a frame without pixels (stride 0).
  std::optional<uint32_t> texture;
  uint64_t fence_value = 0;
};

// Writes frames into the memory of a ring (docs/reference/frames.md, "Writer"), as the
// service's lb-frames does: the slot after the newest, its sequence made odd,
// pixels, slot entry and metadata, the sequence made even (release), then
// `latest` and `published`. Mapping the memory and waking consumers belong to
// the caller (one event per registered consumer, see Consumers()).
class RingWriter {
 public:
  // Bytes of a ring for frames of |width| x |height|.
  static size_t RingSize(uint32_t width, uint32_t height);

  // |memory|: RingSize() bytes, 8-byte aligned, shared with readers. Writes
  // the header; the ring is open afterwards.
  RingWriter(std::span<uint8_t> memory,
             uint32_t width,
             uint32_t height,
             uint32_t writer_pid);
  RingWriter(const RingWriter&) = delete;
  RingWriter& operator=(const RingWriter&) = delete;

  // Publishes one frame of the ring's size captured at |time_us| (host
  // monotonic clock); returns its number, or 0 when the pixels do not fill the
  // frame.
  uint64_t Publish(const FrameIn& frame, uint64_t time_us);

  // lfr 1.1: frames are also published in |count| shared textures of
  // |dxgi_format| on the adapter |adapter_luid| (features bit 0).
  void EnableTextures(uint64_t adapter_luid,
                      uint32_t dxgi_format,
                      uint32_t count);

  // Marks the ring closed: readers reopen by name.
  void Close();

  // The consumer entries: pid in the low 32 bits, kConsumerTextures for a
  // texture consumer, 0 for a free entry.
  std::array<uint64_t, 8> Consumers() const;

  uint32_t width() const { return width_; }
  uint32_t height() const { return height_; }

 private:
  void WriteHeader(uint32_t writer_pid);
  void WritePixels(uint32_t slot, const FrameIn& frame);
  void WriteEntry(uint32_t slot,
                  uint64_t number,
                  uint64_t time_us,
                  const FrameIn& frame,
                  bool texture_only);
  void WriteMeta(uint32_t slot, uint64_t number, const FrameIn& frame);
  void StoreRect(size_t at, const FrameRect& rect);
  // The member at |at| of the shared memory (atomics go through atomic_ref).
  uint32_t& U32(size_t at) const;
  uint64_t& U64(size_t at) const;

  const std::span<uint8_t> memory_;
  const uint32_t width_;
  const uint32_t height_;
  const size_t slot_size_;
};

}  // namespace luzarix::core::frames

#endif  // LUZARIX_CORE_FRAMES_RING_WRITER_H_
