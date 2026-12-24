// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/core/frames/window_stack.h"

#include <algorithm>
#include <cmath>
#include <numeric>

namespace luzarix::core::frames {

namespace {

bool Overlaps(const WindowPlace& a, const WindowPlace& b) {
  return int64_t{a.x} < int64_t{b.x} + b.width &&
         int64_t{b.x} < int64_t{a.x} + a.width &&
         int64_t{a.y} < int64_t{b.y} + b.height &&
         int64_t{b.y} < int64_t{a.y} + a.height;
}

}  // namespace

bool WindowPlace::Contains(int32_t at_x, int32_t at_y) const {
  return !IsEmpty() && at_x >= x && at_y >= y &&
         int64_t{at_x} < int64_t{x} + width &&
         int64_t{at_y} < int64_t{y} + height;
}

std::optional<WindowPlace> PlaceInFrame(const WindowPlace& window,
                                        const WindowPlace& page,
                                        int32_t frame_width) {
  if (window.IsEmpty() || page.IsEmpty() || frame_width <= 0 ||
      !Overlaps(window, page)) {
    return std::nullopt;
  }
  const double scale = static_cast<double>(frame_width) / page.width;
  const auto corner = [scale](int32_t from, int32_t to) {
    return static_cast<int32_t>(
        std::lround((static_cast<double>(to) - from) * scale));
  };
  // Whole pixels for the last part of one, as the window itself has them.
  const auto length = [scale](int32_t dips) {
    constexpr double kNoise = 1e-6;
    return static_cast<int32_t>(std::ceil(dips * scale - kNoise));
  };
  return WindowPlace{corner(page.x, window.x), corner(page.y, window.y),
                     length(window.width), length(window.height)};
}

std::vector<size_t> StackingOrder(std::span<const int> levels) {
  std::vector<size_t> order(levels.size());
  std::iota(order.begin(), order.end(), size_t{0});
  std::stable_sort(order.begin(), order.end(), [&levels](size_t a, size_t b) {
    return levels[a] < levels[b];
  });
  return order;
}

std::optional<size_t> TopmostAt(std::span<const WindowPlace> windows,
                                int32_t x,
                                int32_t y) {
  for (size_t at = windows.size(); at > 0; --at) {
    if (windows[at - 1].Contains(x, y)) {
      return at - 1;
    }
  }
  return std::nullopt;
}

}  // namespace luzarix::core::frames
