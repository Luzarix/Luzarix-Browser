// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_TRACER_HIT_TEST_H_
#define LUZARIX_BROWSER_TRACER_HIT_TEST_H_

#include <cstddef>
#include <map>
#include <optional>
#include <utility>
#include <vector>

#include "base/memory/raw_ref.h"
#include "luzarix/browser/tracer/content_tree.h"
#include "ui/gfx/geometry/point_f.h"
#include "ui/gfx/geometry/rect_f.h"

namespace luzarix::tracer {

// Where a press reaches a node, in device pixels of the main viewport.
struct PressSpot {
  gfx::PointF point;
  // Around |point|: a press anywhere in it reaches the node too. Empty when
  // only the point itself is sure.
  gfx::RectF area;
};

// What lies on top where: Blink hit tested the whole viewport for the page
// content and gave every node its place in that order, frame by frame.
class HitTester {
 public:
  // |tree| holds elements (TreeContent::kElements) and outlives this.
  explicit HitTester(const ContentTree& tree);
  HitTester(const HitTester&) = delete;
  HitTester& operator=(const HitTester&) = delete;
  ~HitTester();

  // The topmost node at |point|, through frames; null when there is none.
  const TreeNode* At(const gfx::PointF& point) const;

  // Another element lies over the middle of what is visible of |node|.
  bool IsCovered(const TreeNode& node) const;

  // Nothing when no visible part of |node| can be pressed.
  std::optional<PressSpot> PressSpotOf(const TreeNode& node) const;

  // The visible box of the innermost scroller around |node| (a frame counts
  // as one), nothing when only the page itself scrolls it.
  std::optional<gfx::RectF> ScrollerOf(const TreeNode& node) const;

 private:
  struct Layer {
    gfx::RectF box;
    int z_order = 0;
    // Its place in ContentTree::nodes.
    size_t node = 0;
  };

  // A press at |point| reaches |node| itself or something inside it.
  bool Reaches(const gfx::PointF& point, const TreeNode& node) const;

  const raw_ref<const ContentTree> tree_;
  std::vector<std::vector<Layer>> layers_;
  // (frame, DOM node id) of an <iframe> → its frame.
  std::map<std::pair<int, int>, int> inner_frames_;
};

}  // namespace luzarix::tracer

#endif  // LUZARIX_BROWSER_TRACER_HIT_TEST_H_
