// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_TRACER_PAGE_MODEL_H_
#define LUZARIX_BROWSER_TRACER_PAGE_MODEL_H_

#include <cstddef>
#include <cstdint>
#include <string>
#include <vector>

#include "base/values.h"
#include "luzarix/browser/tracer/content_tree.h"
#include "luzarix/browser/tracer/frame_details.h"

namespace luzarix::tracer {

struct PageContext {
  std::string url;
  std::string title;
  uint64_t revision = 0;
  // Viewport in CSS pixels and device pixels per CSS pixel.
  double viewport_width = 0;
  double viewport_height = 0;
  double dpr = 1.0;
  // Every element node (scope `full`) or the actionable ones (`interactive`).
  bool all_nodes = false;
  // The model is cut after this many nodes.
  size_t max_nodes = 0;
};

// The lbt/1 page model (docs/reference/tracer.md) of |tree| with the frames'
// details.
base::DictValue PageModel(const ContentTree& tree,
                          const std::vector<FrameDetails>& details,
                          const PageContext& context);

}  // namespace luzarix::tracer

#endif  // LUZARIX_BROWSER_TRACER_PAGE_MODEL_H_
