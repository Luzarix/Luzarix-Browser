// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_TRACER_NODE_MODEL_H_
#define LUZARIX_BROWSER_TRACER_NODE_MODEL_H_

#include <string>

#include "base/values.h"
#include "luzarix/browser/tracer/content_tree.h"
#include "luzarix/common/mojom/tracer.mojom.h"

namespace luzarix::tracer {

// What a node's model needs beyond the node.
struct NodeContext {
  // Device pixels per CSS pixel (APC geometry is in device pixels).
  double dpr = 1.0;
  // The main frame's scroll offset (CSS pixels): viewport to page.
  double scroll_x = 0;
  double scroll_y = 0;
  bool focused = false;
  // Text of the node's <label>, when it has one.
  const std::string* label = nullptr;
};

// The `f<frame>:n<node>` reference.
std::string NodeRef(int frame, int dom_node_id);

// One lbt/1 node from APC's attributes and the frame helper's details (null
// when the frame did not describe it).
base::DictValue NodeModel(const TreeNode& node,
                          const mojom::NodeDetails* details,
                          const NodeContext& context);

}  // namespace luzarix::tracer

#endif  // LUZARIX_BROWSER_TRACER_NODE_MODEL_H_
