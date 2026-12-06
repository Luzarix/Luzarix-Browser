// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/core/frames/ring_writer.h"

#include <cstdint>
#include <cstring>
#include <vector>

#include "luzarix/core/frames/ring_layout.h"
#include "testing/gtest/include/gtest/gtest.h"

namespace luzarix::core::frames {
namespace {

// A ring in ordinary memory, 8-byte aligned.
class Ring {
 public:
  Ring(uint32_t width, uint32_t height)
      : words_(RingWriter::RingSize(width, height) / 8) {}

  std::span<uint8_t> bytes() {
    return {reinterpret_cast<uint8_t*>(words_.data()), words_.size() * 8};
  }
  uint32_t U32(size_t at) {
    uint32_t value;
    std::memcpy(&value, bytes().subspan(at, 4).data(), 4);
    return value;
  }
  uint64_t U64(size_t at) {
    uint64_t value;
    std::memcpy(&value, bytes().subspan(at, 8).data(), 8);
    return value;
  }

 private:
  std::vector<uint64_t> words_;
};

std::vector<uint8_t> Pixels(uint32_t width,
                            uint32_t height,
                            uint32_t stride,
                            uint8_t value) {
  std::vector<uint8_t> pixels(size_t{stride} * height, 0xee);
  for (uint32_t line = 0; line < height; ++line) {
    for (uint32_t i = 0; i < width * 4; ++i) {
      pixels[line * stride + i] = static_cast<uint8_t>(value + line);
    }
  }
  return pixels;
}

TEST(RingWriterTest, TheHeaderIsThatOfLfr1WithBrowserMinor) {
  Ring ring(10, 3);
  RingWriter writer(ring.bytes(), 10, 3, 4242);
  EXPECT_EQ(ring.U32(kAtMagic), kMagic);
  EXPECT_EQ(ring.U32(kAtVersion), 0x00010001u);
  EXPECT_EQ(ring.U32(kAtHeaderSize), 4096u);
  EXPECT_EQ(ring.U32(kAtSlotCount), 3u);
  EXPECT_EQ(ring.U64(kAtSlotSize), 4096u);
  EXPECT_EQ(ring.U64(kAtSlotOffset), 4096u);
  EXPECT_EQ(ring.U32(kAtWriterPid), 4242u);
  EXPECT_EQ(ring.U32(kAtState), kStateOpen);
  EXPECT_EQ(RingWriter::RingSize(10, 3), 4096u * 4);
}

TEST(RingWriterTest, FramesGoToTheSlotAfterTheNewest) {
  Ring ring(10, 3);
  RingWriter writer(ring.bytes(), 10, 3, 1);
  const std::vector<uint8_t> first = Pixels(10, 3, 48, 1);
  const FrameRect content{0, 2, 10, 1};
  EXPECT_EQ(writer.Publish({first, 48, 1250, content, {}}, 777), 1u);
  // The first frame lands in slot 1 (`latest` starts at 0), as in lb-frames.
  EXPECT_EQ(ring.U32(kAtLatest), 1u);
  EXPECT_EQ(ring.U64(kAtPublished), 1u);
  EXPECT_EQ(ring.U64(SlotEntry(1, kSlotSeq)), 2u);
  EXPECT_EQ(ring.U64(SlotEntry(1, kSlotFrame)), 1u);
  EXPECT_EQ(ring.U64(SlotEntry(1, kSlotTimeUs)), 777u);
  EXPECT_EQ(ring.U32(SlotEntry(1, kSlotStride)), 40u);
  EXPECT_EQ(ring.U32(SlotEntry(1, kSlotFormat)), kFormatXr24);
  EXPECT_EQ(ring.U64(MetaEntry(1, kMetaFrame)), 1u);
  EXPECT_EQ(ring.U32(MetaEntry(1, kMetaDprMilli)), 1250u);
  EXPECT_EQ(ring.U32(MetaEntry(1, kMetaContent + 4)), 2u);
  // Rows are packed: the source stride's padding is not copied.
  const size_t slot1 = kHeaderSize + 4096;
  EXPECT_EQ(ring.bytes()[slot1 + 39], 1);
  EXPECT_EQ(ring.bytes()[slot1 + 40], 2);

  const std::vector<uint8_t> second = Pixels(10, 3, 40, 9);
  EXPECT_EQ(writer.Publish({second, 40, 1000, content, {}}, 778), 2u);
  EXPECT_EQ(ring.U32(kAtLatest), 2u);
  EXPECT_EQ(writer.Publish({second, 40, 1000, content, {}}, 779), 3u);
  EXPECT_EQ(ring.U32(kAtLatest), 0u);
  EXPECT_EQ(ring.U64(SlotEntry(0, kSlotFrame)), 3u);
}

TEST(RingWriterTest, ShortPixelsAreRefused) {
  Ring ring(10, 3);
  RingWriter writer(ring.bytes(), 10, 3, 1);
  const std::vector<uint8_t> short_rows(100);
  EXPECT_EQ(writer.Publish({short_rows, 40, 1000, {}, {}}, 1), 0u);
  EXPECT_EQ(writer.Publish({short_rows, 20, 1000, {}, {}}, 1), 0u);
  EXPECT_EQ(ring.U64(kAtPublished), 0u);
}

TEST(RingWriterTest, MoreThanEightDamageRectanglesBecomeTheirBounds) {
  Ring ring(100, 100);
  RingWriter writer(ring.bytes(), 100, 100, 1);
  const std::vector<uint8_t> pixels = Pixels(100, 100, 400, 0);
  std::vector<FrameRect> damage;
  for (uint32_t i = 0; i < 9; ++i) {
    damage.push_back({i * 10, i, 5, 5});
  }
  writer.Publish({pixels, 400, 1000, {}, damage}, 1);
  EXPECT_EQ(ring.U32(MetaEntry(1, kMetaDamageCount)), 1u);
  EXPECT_EQ(ring.U32(MetaEntry(1, kMetaDamage + 8)), 85u);
  EXPECT_EQ(ring.U32(MetaEntry(1, kMetaDamage + 12)), 13u);

  damage.resize(2);
  writer.Publish({pixels, 400, 1000, {}, damage}, 2);
  EXPECT_EQ(ring.U32(MetaEntry(2, kMetaDamageCount)), 2u);
  EXPECT_EQ(ring.U32(MetaEntry(2, kMetaDamage + kRectSize)), 10u);
}

TEST(RingWriterTest, ClosingAndConsumers) {
  Ring ring(10, 3);
  RingWriter writer(ring.bytes(), 10, 3, 1);
  std::memcpy(ring.bytes().subspan(kAtConsumers + 8, 8).data(),
              &kConsumerTextures, 8);
  EXPECT_EQ(writer.Consumers()[1], kConsumerTextures);
  EXPECT_EQ(writer.Consumers()[0], 0u);
  writer.Close();
  EXPECT_EQ(ring.U32(kAtState), kStateClosed);
}

TEST(RingWriterTest, TextureFramesFollowLfr11) {
  Ring ring(10, 3);
  RingWriter writer(ring.bytes(), 10, 3, 1);
  writer.EnableTextures(0x1122334455667788ull, 87, 3);
  EXPECT_EQ(ring.U32(kAtFeatures), kFeatureTextures);
  EXPECT_EQ(ring.U64(kAtTextureBlock + kTexAdapterLuid), 0x1122334455667788ull);
  EXPECT_EQ(ring.U32(kAtTextureBlock + kTexDxgiFormat), 87u);
  EXPECT_EQ(ring.U32(kAtTextureBlock + kTexCount), 3u);
  EXPECT_EQ(ring.U32(kAtTextureBlock + kTexWidth), 10u);
  EXPECT_EQ(ring.U32(kAtTextureBlock + kTexHeight), 3u);

  // Without a pixel consumer: a texture-only frame, stride 0.
  FrameIn frame;
  frame.texture = 2;
  frame.fence_value = 41;
  EXPECT_EQ(writer.Publish(frame, 5), 1u);
  EXPECT_EQ(ring.U32(SlotEntry(1, kSlotStride)), 0u);
  EXPECT_EQ(ring.U32(SlotEntry(1, kSlotTexture)), 3u);
  EXPECT_EQ(ring.U64(SlotEntry(1, kSlotFenceValue)), 41u);

  // With pixels too.
  const std::vector<uint8_t> pixels = Pixels(10, 3, 40, 1);
  frame.pixels = pixels;
  frame.stride = 40;
  frame.texture = 0;
  frame.fence_value = 42;
  EXPECT_EQ(writer.Publish(frame, 6), 2u);
  EXPECT_EQ(ring.U32(SlotEntry(2, kSlotStride)), 40u);
  EXPECT_EQ(ring.U32(SlotEntry(2, kSlotTexture)), 1u);

  // A pixel frame after texture frames clears the slot's texture.
  frame.texture.reset();
  EXPECT_EQ(writer.Publish(frame, 7), 3u);
  EXPECT_EQ(ring.U32(SlotEntry(0, kSlotTexture)), 0u);
  EXPECT_EQ(ring.U64(SlotEntry(0, kSlotFenceValue)), 0u);
}

}  // namespace
}  // namespace luzarix::core::frames
