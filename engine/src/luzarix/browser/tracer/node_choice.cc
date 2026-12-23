// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/tracer/node_choice.h"

#include <utility>

namespace luzarix::tracer {

namespace {

base::ListValue OptionsOf(const TreeNode& node) {
  base::ListValue out;
  for (const optimization_guide::proto::SelectOption& option :
       node.attributes->form_control_data().select_options()) {
    base::DictValue item;
    item.Set("value", option.value());
    item.Set("label", option.text());
    item.Set("selected", option.is_selected());
    item.Set("disabled", option.is_disabled());
    out.Append(std::move(item));
  }
  return out;
}

NodeAction ActionOn(const HitTester& hits,
                    const TreeNode& node,
                    float density) {
  NodeAction out;
  out.press = hits.PressSpotOf(node);
  if (out.press) {
    out.press->point.InvScale(density);
    out.press->area.InvScale(density);
  }
  out.scroller = hits.ScrollerOf(node);
  if (out.scroller) {
    out.scroller->InvScale(density);
  }
  out.options = OptionsOf(node);
  return out;
}

}  // namespace

NodeAction KeepNodes(ContentTree& tree,
                     std::vector<TreeNode> nodes,
                     float density) {
  NodeAction action;
  {
    const HitTester hits(tree);
    for (TreeNode& node : nodes) {
      node.covered = hits.IsCovered(node);
    }
    if (!nodes.empty()) {
      action = ActionOn(hits, nodes.front(), density);
    }
  }
  tree.nodes = std::move(nodes);
  return action;
}

void KeepTopmost(ContentTree& tree, const gfx::PointF& point, float density) {
  std::vector<TreeNode> nodes;
  if (const TreeNode* top =
          HitTester(tree).At(gfx::ScalePoint(point, density))) {
    nodes.push_back(*top);
  }
  tree.nodes = std::move(nodes);
}

void MarkCovered(ContentTree& tree) {
  const HitTester hits(tree);
  for (TreeNode& node : tree.nodes) {
    node.covered = hits.IsCovered(node);
  }
}

}  // namespace luzarix::tracer
