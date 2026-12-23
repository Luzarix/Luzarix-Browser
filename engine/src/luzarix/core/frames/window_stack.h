// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_CORE_FRAMES_WINDOW_STACK_H_
#define LUZARIX_CORE_FRAMES_WINDOW_STACK_H_

#include <cstddef>
#include <cstdint>
#include <optional>
#include <span>
#include <vector>

namespace luzarix::core::frames {

// The place of a window: on the screen, in DIPs, or in a frame, in pixels.
struct WindowPlace {
  int32_t x = 0;
  int32_t y = 0;
  int32_t width = 0;
  int32_t height = 0;

  bool operator==(const WindowPlace&) const = default;

  bool IsEmpty() const { return width <= 0 || height <= 0; }
  bool Contains(int32_t at_x, int32_t at_y) const;
};

// Where a |window| in front of a |page|, both on the screen, is in the page's
// frame, which is |frame_width| pixels wide: its corner may lie outside. None
// for a window beside the page.
std::optional<WindowPlace> PlaceInFrame(const WindowPlace& window,
                                        const WindowPlace& page,
                                        int32_t frame_width);

// The order in which windows cover each other, the lowest first, for |levels|
// given in the order the windows opened: a higher level is in front of a lower
// one, of the same level the younger is in front.
std::vector<size_t> StackingOrder(std::span<const int> levels);

// The one of |windows|, the lowest first, a pointer at a point reaches.
std::optional<size_t> TopmostAt(std::span<const WindowPlace> windows,
                                int32_t x,
                                int32_t y);

}  // namespace luzarix::core::frames

#endif  // LUZARIX_CORE_FRAMES_WINDOW_STACK_H_
