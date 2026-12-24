// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_CONTROL_PAGE_MARKS_H_
#define LUZARIX_BROWSER_CONTROL_PAGE_MARKS_H_

#include <string>
#include <vector>

#include "base/values.h"
#include "third_party/skia/include/core/SkBitmap.h"
#include "ui/gfx/geometry/rect.h"

// Labelled boxes over a copy of a page's picture; the page itself has none.
namespace luzarix::control {

struct PageMark {
  std::string label;
  // In the pixels of the picture.
  gfx::Rect box;
};

// The marks of a list of {label, box: {x, y, width, height}}.
std::vector<PageMark> MarksOf(const base::ListValue& list);

// |picture| with |marks| over it: a frame each and its label above the frame,
// or inside where the picture ends.
SkBitmap WithMarks(const SkBitmap& picture, const std::vector<PageMark>& marks);

}  // namespace luzarix::control

#endif  // LUZARIX_BROWSER_CONTROL_PAGE_MARKS_H_
