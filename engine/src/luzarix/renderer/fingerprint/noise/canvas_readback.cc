// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0
//
// The readback points follow Fury's canvas noise (core/patches/
// 0030-canvas-noise.patch, commit 53f7807), BSD-3-Clause; see NOTICE.

#include "luzarix/renderer/fingerprint/noise/canvas_readback.h"

#include <algorithm>

#include "base/compiler_specific.h"
#include "base/containers/span.h"
#include "luzarix/core/noise/canvas_edge_noise.h"
#include "luzarix/core/noise/seed.h"
#include "luzarix/renderer/fingerprint/process_model.h"
#include "third_party/skia/include/core/SkColorSpace.h"
#include "third_party/skia/include/core/SkImageInfo.h"

namespace luzarix::fingerprint {

namespace {

std::optional<uint64_t> CanvasKey() {
  const core::DeviceModel* model = ModelFor("canvas");
  if (!model || !model->noise.canvas) {
    return std::nullopt;
  }
  return core::CanvasNoiseKey(core::Seed(model->noise.seed));
}

bool EightBitRgba(SkColorType type) {
  return type == kRGBA_8888_SkColorType || type == kBGRA_8888_SkColorType;
}

// The pixels of |pixmap| as bytes.
base::span<uint8_t> Bytes(const SkPixmap& pixmap) {
  // SAFETY: an SkPixmap addresses computeByteSize() bytes from addr().
  return UNSAFE_BUFFERS(base::span(static_cast<uint8_t*>(pixmap.writable_addr()),
                                   pixmap.computeByteSize()));
}

}  // namespace

std::optional<std::vector<uint8_t>> NoisedEncoderPixels(const SkPixmap& src) {
  const std::optional<uint64_t> key = CanvasKey();
  if (!key || !src.addr() || src.rowBytes() == 0 || src.width() <= 0 ||
      src.height() <= 0 || !EightBitRgba(src.colorType())) {
    return std::nullopt;
  }
  const size_t row_bytes = src.rowBytes();
  const size_t total = row_bytes * static_cast<size_t>(src.height());
  const bool unpremul = src.alphaType() == kUnpremul_SkAlphaType;
  const SkImageInfo premul =
      unpremul ? src.info().makeAlphaType(kPremul_SkAlphaType) : src.info();
  std::vector<uint8_t> original(total);
  if (!src.readPixels(SkPixmap(premul, original.data(), row_bytes))) {
    return std::nullopt;
  }
  std::vector<uint8_t> noised = original;
  core::EdgeNoiseLayout layout;
  layout.row_bytes = row_bytes;
  layout.covered = {0, 0, src.width(), src.height()};
  layout.noised = layout.covered;
  layout.canvas_width = src.width();
  layout.canvas_height = src.height();
  layout.bgra = src.colorType() == kBGRA_8888_SkColorType;
  core::ApplyEdgeNoise(*key, original, noised, layout);
  if (noised == original) {
    return std::nullopt;
  }
  const base::span<uint8_t> source = Bytes(src);
  std::vector<uint8_t> out(total);
  std::ranges::copy(source, out.begin());
  core::WriteNoised(original, noised, row_bytes, layout.covered, out,
                    row_bytes, unpremul);
  return out;
}

void NoiseImageData(CanvasReader read,
                    SkISize canvas,
                    SkIPoint origin,
                    const SkPixmap& out) {
  const std::optional<uint64_t> key = CanvasKey();
  if (!key || !out.writable_addr() || out.rowBytes() == 0 ||
      out.colorType() != kRGBA_8888_SkColorType) {
    return;
  }
  // The region with a one-pixel margin for its neighbours, clipped to the
  // canvas, and the part of it that is noised.
  core::PixelRect covered = {std::max(0, origin.x() - 1),
                             std::max(0, origin.y() - 1), 0, 0};
  covered.width = std::min(canvas.width(), origin.x() + out.width() + 1) -
                  covered.x;
  covered.height = std::min(canvas.height(), origin.y() + out.height() + 1) -
                   covered.y;
  core::PixelRect inner = {std::max(0, origin.x()), std::max(0, origin.y()), 0,
                           0};
  inner.width = std::min(canvas.width(), origin.x() + out.width()) - inner.x;
  inner.height = std::min(canvas.height(), origin.y() + out.height()) - inner.y;
  if (covered.width <= 0 || covered.height <= 0 || inner.width <= 0 ||
      inner.height <= 0) {
    return;
  }
  const SkImageInfo premul = SkImageInfo::Make(
      covered.width, covered.height, kRGBA_8888_SkColorType,
      kPremul_SkAlphaType, out.info().refColorSpace());
  const size_t row_bytes = premul.minRowBytes();
  std::vector<uint8_t> original(row_bytes * static_cast<size_t>(covered.height));
  if (!read(premul, original.data(), row_bytes, covered.x, covered.y)) {
    return;
  }
  std::vector<uint8_t> noised = original;
  core::EdgeNoiseLayout layout;
  layout.row_bytes = row_bytes;
  layout.covered = covered;
  layout.noised = inner;
  layout.canvas_width = canvas.width();
  layout.canvas_height = canvas.height();
  core::ApplyEdgeNoise(*key, original, noised, layout);
  const size_t offset =
      static_cast<size_t>(inner.y - origin.y()) * out.rowBytes() +
      static_cast<size_t>(inner.x - origin.x()) * 4;
  core::WriteNoised(original, noised, row_bytes,
                    {inner.x - covered.x, inner.y - covered.y, inner.width,
                     inner.height},
                    Bytes(out).subspan(offset), out.rowBytes(),
                    out.alphaType() != kPremul_SkAlphaType);
}

}  // namespace luzarix::fingerprint
