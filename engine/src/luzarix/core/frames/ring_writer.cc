// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/core/frames/ring_writer.h"

#include <algorithm>
#include <atomic>

#include "luzarix/core/frames/ring_layout.h"

namespace luzarix::core::frames {

namespace {

constexpr auto kRelaxed = std::memory_order_relaxed;
constexpr auto kRelease = std::memory_order_release;
constexpr auto kAcquire = std::memory_order_acquire;

}  // namespace

FrameRect FrameRect::Union(const FrameRect& other) const {
  const uint32_t left = std::min(x, other.x);
  const uint32_t top = std::min(y, other.y);
  const uint32_t right = std::max(x + width, other.x + other.width);
  const uint32_t bottom = std::max(y + height, other.y + other.height);
  return {left, top, right - left, bottom - top};
}

// static
size_t RingWriter::RingSize(uint32_t width, uint32_t height) {
  return kHeaderSize + kWriterSlots * SlotSize(width * 4, height);
}

RingWriter::RingWriter(std::span<uint8_t> memory,
                       uint32_t width,
                       uint32_t height,
                       uint32_t writer_pid)
    : memory_(memory),
      width_(width),
      height_(height),
      slot_size_(SlotSize(width * 4, height)) {
  WriteHeader(writer_pid);
}

uint32_t& RingWriter::U32(size_t at) const {
  return *reinterpret_cast<uint32_t*>(
      memory_.subspan(at, sizeof(uint32_t)).data());
}

uint64_t& RingWriter::U64(size_t at) const {
  return *reinterpret_cast<uint64_t*>(
      memory_.subspan(at, sizeof(uint64_t)).data());
}

void RingWriter::WriteHeader(uint32_t writer_pid) {
  const uint32_t version = uint32_t{kMajor} | (uint32_t{kMinor} << 16);
  std::atomic_ref(U32(kAtVersion)).store(version, kRelaxed);
  std::atomic_ref(U32(kAtHeaderSize))
      .store(static_cast<uint32_t>(kHeaderSize), kRelaxed);
  std::atomic_ref(U32(kAtSlotCount)).store(kWriterSlots, kRelaxed);
  std::atomic_ref(U64(kAtSlotSize)).store(slot_size_, kRelaxed);
  std::atomic_ref(U64(kAtSlotOffset)).store(kHeaderSize, kRelaxed);
  std::atomic_ref(U32(kAtWriterPid)).store(writer_pid, kRelaxed);
  std::atomic_ref(U32(kAtFeatures)).store(0, kRelaxed);
  std::atomic_ref(U32(kAtState)).store(kStateOpen, kRelaxed);
  std::atomic_ref(U32(kAtMagic)).store(kMagic, kRelease);
}

uint64_t RingWriter::Publish(const FrameIn& frame, uint64_t time_us) {
  const size_t row = size_t{width_} * 4;
  const bool texture_only = frame.texture && frame.pixels.empty();
  if (!texture_only &&
      (frame.stride < row ||
       frame.pixels.size() < (height_ - 1) * size_t{frame.stride} + row)) {
    return 0;
  }
  const uint32_t slot =
      (std::atomic_ref(U32(kAtLatest)).load(kRelaxed) + 1) % kWriterSlots;
  const uint64_t number = std::atomic_ref(U64(kAtPublished)).load(kRelaxed) + 1;
  std::atomic_ref seq(U64(SlotEntry(slot, kSlotSeq)));
  const uint64_t begin = seq.load(kRelaxed) | 1;
  seq.store(begin, kRelaxed);
  std::atomic_thread_fence(kRelease);
  if (!texture_only) {
    WritePixels(slot, frame);
  }
  WriteEntry(slot, number, time_us, frame, texture_only);
  WriteMeta(slot, number, frame);
  seq.store(begin + 1, kRelease);
  std::atomic_ref(U32(kAtLatest)).store(slot, kRelease);
  std::atomic_ref(U64(kAtPublished)).store(number, kRelease);
  return number;
}

void RingWriter::WritePixels(uint32_t slot, const FrameIn& frame) {
  const size_t row = size_t{width_} * 4;
  const size_t base = kHeaderSize + slot * slot_size_;
  for (size_t line = 0; line < height_; ++line) {
    std::ranges::copy(frame.pixels.subspan(line * frame.stride, row),
                      memory_.subspan(base + line * row, row).begin());
  }
}

void RingWriter::WriteEntry(uint32_t slot,
                            uint64_t number,
                            uint64_t time_us,
                            const FrameIn& frame,
                            bool texture_only) {
  std::atomic_ref(U64(SlotEntry(slot, kSlotFrame))).store(number, kRelaxed);
  std::atomic_ref(U64(SlotEntry(slot, kSlotTimeUs))).store(time_us, kRelaxed);
  std::atomic_ref(U32(SlotEntry(slot, kSlotWidth))).store(width_, kRelaxed);
  std::atomic_ref(U32(SlotEntry(slot, kSlotHeight))).store(height_, kRelaxed);
  std::atomic_ref(U32(SlotEntry(slot, kSlotStride)))
      .store(texture_only ? 0 : width_ * 4, kRelaxed);
  std::atomic_ref(U32(SlotEntry(slot, kSlotFormat)))
      .store(kFormatXr24, kRelaxed);
  std::atomic_ref(U32(SlotEntry(slot, kSlotTexture)))
      .store(frame.texture ? *frame.texture + 1 : 0, kRelaxed);
  std::atomic_ref(U64(SlotEntry(slot, kSlotFenceValue)))
      .store(frame.texture ? frame.fence_value : 0, kRelaxed);
}

void RingWriter::WriteMeta(uint32_t slot,
                           uint64_t number,
                           const FrameIn& frame) {
  std::atomic_ref(U64(MetaEntry(slot, kMetaFrame))).store(number, kRelaxed);
  std::atomic_ref(U32(MetaEntry(slot, kMetaDprMilli)))
      .store(frame.dpr_milli, kRelaxed);
  StoreRect(MetaEntry(slot, kMetaContent), frame.content);
  uint32_t count = 0;
  if (frame.damage.size() > kMaxDamage) {
    FrameRect merged = frame.damage.front();
    for (const FrameRect& rect : frame.damage) {
      merged = merged.Union(rect);
    }
    StoreRect(MetaEntry(slot, kMetaDamage), merged);
    count = 1;
  } else {
    for (const FrameRect& rect : frame.damage) {
      StoreRect(MetaEntry(slot, kMetaDamage + count * kRectSize), rect);
      ++count;
    }
  }
  std::atomic_ref(U32(MetaEntry(slot, kMetaDamageCount)))
      .store(count, kRelaxed);
}

void RingWriter::StoreRect(size_t at, const FrameRect& rect) {
  std::atomic_ref(U32(at)).store(rect.x, kRelaxed);
  std::atomic_ref(U32(at + 4)).store(rect.y, kRelaxed);
  std::atomic_ref(U32(at + 8)).store(rect.width, kRelaxed);
  std::atomic_ref(U32(at + 12)).store(rect.height, kRelaxed);
}

void RingWriter::EnableTextures(uint64_t adapter_luid,
                                uint32_t dxgi_format,
                                uint32_t count) {
  std::atomic_ref(U64(kAtTextureBlock + kTexAdapterLuid))
      .store(adapter_luid, kRelaxed);
  std::atomic_ref(U32(kAtTextureBlock + kTexDxgiFormat))
      .store(dxgi_format, kRelaxed);
  std::atomic_ref(U32(kAtTextureBlock + kTexCount)).store(count, kRelaxed);
  std::atomic_ref(U32(kAtTextureBlock + kTexWidth)).store(width_, kRelaxed);
  std::atomic_ref(U32(kAtTextureBlock + kTexHeight)).store(height_, kRelaxed);
  std::atomic_ref(U32(kAtFeatures)).store(kFeatureTextures, kRelease);
}

void RingWriter::Close() {
  std::atomic_ref(U32(kAtState)).store(kStateClosed, kRelease);
}

std::array<uint64_t, 8> RingWriter::Consumers() const {
  std::array<uint64_t, 8> consumers{};
  for (size_t index = 0; index < consumers.size(); ++index) {
    consumers[index] =
        std::atomic_ref(U64(kAtConsumers + index * 8)).load(kAcquire);
  }
  return consumers;
}

}  // namespace luzarix::core::frames
