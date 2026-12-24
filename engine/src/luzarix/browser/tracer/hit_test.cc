// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/tracer/hit_test.h"

#include <algorithm>
#include <array>

namespace luzarix::tracer {

namespace {

namespace proto = optimization_guide::proto;

// Where in a box a press is tried: the middle first.
constexpr std::array<std::pair<float, float>, 9> kSpots = {{{.5f, .5f},
                                                            {.25f, .5f},
                                                            {.75f, .5f},
                                                            {.5f, .25f},
                                                            {.5f, .75f},
                                                            {.25f, .25f},
                                                            {.75f, .25f},
                                                            {.25f, .75f},
                                                            {.75f, .75f}}};

gfx::RectF BoxOf(const proto::BoundingRect& rect) {
  return gfx::RectF(rect.x(), rect.y(), rect.width(), rect.height());
}

gfx::RectF VisibleBoxOf(const TreeNode& node) {
  return BoxOf(node.attributes->geometry().visible_bounding_box());
}

// The visible pieces of a node: one per line of a link that wraps.
std::vector<gfx::RectF> PiecesOf(const TreeNode& node) {
  std::vector<gfx::RectF> pieces;
  for (const proto::BoundingRect& piece :
       node.attributes->geometry().fragment_visible_bounding_boxes()) {
    pieces.push_back(BoxOf(piece));
  }
  if (pieces.empty()) {
    pieces.push_back(VisibleBoxOf(node));
  }
  return pieces;
}

gfx::PointF SpotIn(const gfx::RectF& box, const std::pair<float, float>& spot) {
  return gfx::PointF(box.x() + box.width() * spot.first,
                     box.y() + box.height() * spot.second);
}

// |inner| is |outer| or inside it.
bool IsWithin(const TreeNode& inner, const TreeNode& outer) {
  return inner.begin >= outer.begin && inner.begin < outer.end;
}

bool Scrolls(const TreeNode& node) {
  const proto::ScrollerInfo& info =
      node.attributes->interaction_info().scroller_info();
  return node.attributes->has_iframe_data() ||
         info.user_scrollable_vertical() || info.user_scrollable_horizontal();
}

}  // namespace

HitTester::HitTester(const ContentTree& tree)
    : tree_(tree), layers_(tree.frames.size()) {
  for (size_t frame = 1; frame < tree.frames.size(); ++frame) {
    const TreeFrame& inner = tree.frames[frame];
    inner_frames_[{inner.parent, inner.owner_dom_node_id}] =
        static_cast<int>(frame);
  }
  for (const TreeNode& node : tree.nodes) {
    const proto::InteractionInfo& info = node.attributes->interaction_info();
    if (info.has_document_scoped_z_order()) {
      layers_[node.frame].push_back(
          {VisibleBoxOf(node), info.document_scoped_z_order(), node.begin});
    }
  }
}

HitTester::~HitTester() = default;

const TreeNode* HitTester::At(const gfx::PointF& point) const {
  const TreeNode* found = nullptr;
  int frame = 0;
  while (true) {
    const Layer* top = nullptr;
    for (const Layer& layer : layers_[frame]) {
      if (layer.box.Contains(point) && (!top || top->z_order < layer.z_order)) {
        top = &layer;
      }
    }
    if (!top) {
      return found;
    }
    found = &tree_->nodes[top->node];
    const auto inner = inner_frames_.find({frame, found->dom_node_id});
    if (inner == inner_frames_.end()) {
      return found;
    }
    frame = inner->second;
  }
}

bool HitTester::IsCovered(const TreeNode& node) const {
  const gfx::RectF box = VisibleBoxOf(node);
  const TreeNode* top = box.IsEmpty() ? nullptr : At(box.CenterPoint());
  // Its parent there: a line break in a link, a rounded corner.
  return top && !IsWithin(*top, node) && !IsWithin(node, *top);
}

bool HitTester::Reaches(const gfx::PointF& point, const TreeNode& node) const {
  const TreeNode* top = At(point);
  return top && IsWithin(*top, node);
}

std::optional<PressSpot> HitTester::PressSpotOf(const TreeNode& node) const {
  std::optional<PressSpot> found;
  for (const gfx::RectF& piece : PiecesOf(node)) {
    size_t reached = 0;
    std::optional<gfx::PointF> first;
    for (const auto& spot : kSpots) {
      const gfx::PointF point = SpotIn(piece, spot);
      if (!piece.IsEmpty() && Reaches(point, node)) {
        ++reached;
        first = first.value_or(point);
      }
    }
    if (reached == kSpots.size()) {
      return PressSpot{*first, gfx::RectF(SpotIn(piece, {.25f, .25f}),
                                          gfx::ScaleSize(piece.size(), .5f))};
    }
    if (first && !found) {
      found = PressSpot{*first, gfx::RectF(*first, gfx::SizeF())};
    }
  }
  return found;
}

std::optional<gfx::RectF> HitTester::ScrollerOf(const TreeNode& node) const {
  for (size_t index = std::min(node.begin, tree_->nodes.size()); index-- > 0;) {
    const TreeNode& around = tree_->nodes[index];
    if (around.end > node.begin && Scrolls(around) &&
        !VisibleBoxOf(around).IsEmpty()) {
      return VisibleBoxOf(around);
    }
  }
  return std::nullopt;
}

}  // namespace luzarix::tracer
