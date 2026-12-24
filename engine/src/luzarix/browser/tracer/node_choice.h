// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_TRACER_NODE_CHOICE_H_
#define LUZARIX_BROWSER_TRACER_NODE_CHOICE_H_

#include <optional>
#include <vector>

#include "base/values.h"
#include "luzarix/browser/tracer/content_tree.h"
#include "luzarix/browser/tracer/hit_test.h"
#include "ui/gfx/geometry/point_f.h"
#include "ui/gfx/geometry/rect_f.h"

namespace luzarix::tracer {

// How to act on a node, in CSS pixels of the viewport.
struct NodeAction {
  // Where a press reaches it.
  std::optional<PressSpot> press;
  // The visible box of the innermost scroller around it.
  std::optional<gfx::RectF> scroller;
  // The options of a <select>: value, label, selected, disabled.
  base::ListValue options;
};

// Leaves only |nodes|, taken from |tree|, in it. How to act on the first one
// is read from the whole tree before that; |density| is the page's device
// pixels per CSS pixel.
NodeAction KeepNodes(ContentTree& tree,
                     std::vector<TreeNode> nodes,
                     float density);

// Leaves only the topmost node at |point| (CSS pixels of the viewport).
void KeepTopmost(ContentTree& tree, const gfx::PointF& point, float density);

// Finds out which nodes of |tree| lie under others.
void MarkCovered(ContentTree& tree);

}  // namespace luzarix::tracer

#endif  // LUZARIX_BROWSER_TRACER_NODE_CHOICE_H_
