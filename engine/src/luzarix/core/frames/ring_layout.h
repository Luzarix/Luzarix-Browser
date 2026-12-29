// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_CORE_FRAMES_RING_LAYOUT_H_
#define LUZARIX_CORE_FRAMES_RING_LAYOUT_H_

#include <cstddef>
#include <cstdint>

// Byte offsets of the frame ring (docs/reference/frames.md), equal to the service's
// lb-formats ring_layout.rs (a test of engine/tests/build compares them): the
// header and slot table of Luzarix Emulator's lfr/1, texture frames of lfr 1.1,
// frame metadata of the browser (minor version 1).
namespace luzarix::core::frames {

inline constexpr uint32_t kMagic = 0x3152464c;  // "LFR1", little-endian
inline constexpr uint16_t kMajor = 1;
inline constexpr uint16_t kMinor = 1;
inline constexpr size_t kHeaderSize = 4096;
inline constexpr uint32_t kWriterSlots = 3;
inline constexpr size_t kMaxSlots = 4;
inline constexpr size_t kMaxConsumers = 8;

inline constexpr size_t kAtMagic = 0;
inline constexpr size_t kAtVersion = 4;
inline constexpr size_t kAtHeaderSize = 8;
inline constexpr size_t kAtSlotCount = 12;
inline constexpr size_t kAtSlotSize = 16;
inline constexpr size_t kAtSlotOffset = 24;
inline constexpr size_t kAtWriterPid = 32;
inline constexpr size_t kAtState = 36;
inline constexpr size_t kAtPublished = 40;
inline constexpr size_t kAtLatest = 48;
inline constexpr size_t kAtFeatures = 52;
inline constexpr size_t kAtConsumers = 64;
inline constexpr size_t kAtSlots = 128;
inline constexpr size_t kSlotEntry = 64;
inline constexpr size_t kAtTextureBlock = 384;
inline constexpr size_t kTextureBlock = 64;
inline constexpr size_t kTexAdapterLuid = 0;
inline constexpr size_t kTexDxgiFormat = 8;
inline constexpr size_t kTexCount = 12;
inline constexpr size_t kTexWidth = 16;
inline constexpr size_t kTexHeight = 20;
inline constexpr size_t kAtMeta = 512;
inline constexpr size_t kMetaEntry = 256;

inline constexpr size_t kSlotSeq = 0;
inline constexpr size_t kSlotFrame = 8;
inline constexpr size_t kSlotTimeUs = 16;
inline constexpr size_t kSlotWidth = 24;
inline constexpr size_t kSlotHeight = 28;
inline constexpr size_t kSlotStride = 32;
inline constexpr size_t kSlotFormat = 36;
inline constexpr size_t kSlotTexture = 40;
inline constexpr size_t kSlotFenceValue = 48;

inline constexpr size_t kMetaFrame = 0;
inline constexpr size_t kMetaDprMilli = 8;
inline constexpr size_t kMetaDamageCount = 12;
inline constexpr size_t kMetaContent = 16;
inline constexpr size_t kMetaDamage = 32;
inline constexpr size_t kMaxDamage = 8;
inline constexpr size_t kRectSize = 16;

inline constexpr uint32_t kStateOpen = 1;
inline constexpr uint32_t kStateClosed = 2;
inline constexpr uint32_t kFeatureTextures = 1;
inline constexpr uint64_t kConsumerTextures = uint64_t{1} << 32;
inline constexpr uint64_t kConsumerPid = 0xffffffff;
inline constexpr uint32_t kFormatXr24 = 0x34325258;  // "XR24": B, G, R, X

static_assert(kAtSlots + kMaxSlots * kSlotEntry <= kAtTextureBlock);
static_assert(kAtMeta + kMaxSlots * kMetaEntry <= kHeaderSize);
static_assert(kMetaDamage + kMaxDamage * kRectSize <= kMetaEntry);

// Offset of |member| in the slot table entry of |slot|.
constexpr size_t SlotEntry(uint32_t slot, size_t member) {
  return kAtSlots + slot * kSlotEntry + member;
}

// Offset of |member| in the metadata entry of |slot|.
constexpr size_t MetaEntry(uint32_t slot, size_t member) {
  return kAtMeta + slot * kMetaEntry + member;
}

// Bytes of one slot of |stride| x |height|, rounded up to whole pages.
constexpr size_t SlotSize(uint32_t stride, uint32_t height) {
  const size_t bytes = size_t{stride} * height;
  return (bytes + 4095) / 4096 * 4096;
}

}  // namespace luzarix::core::frames

#endif  // LUZARIX_CORE_FRAMES_RING_LAYOUT_H_
