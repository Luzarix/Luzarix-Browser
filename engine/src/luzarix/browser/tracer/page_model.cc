// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/tracer/page_model.h"

#include "base/numerics/safe_conversions.h"
#include "luzarix/browser/tracer/node_model.h"

namespace luzarix::tracer {

namespace {

base::ListValue Frames(const ContentTree& tree,
                       const std::vector<FrameDetails>& details) {
  base::ListValue out;
  const std::string& main_origin = tree.frames[0].origin;
  for (size_t index = 0; index < tree.frames.size(); ++index) {
    const TreeFrame& frame = tree.frames[index];
    base::DictValue item;
    item.Set("index", static_cast<int>(index));
    if (frame.parent >= 0) {
      item.Set("parent", frame.parent);
      item.Set("owner", NodeRef(frame.parent, frame.owner_dom_node_id));
      item.Set("cross_origin", frame.origin != main_origin);
    }
    item.Set("url", frame.url);
    item.Set("origin", frame.origin);
    const mojom::FrameDetailsPtr& answer = details[index].frame;
    if (answer && !answer->name.empty()) {
      item.Set("name", answer->name);
    }
    out.Append(std::move(item));
  }
  return out;
}

base::DictValue Scroll(const mojom::FrameDetails* main) {
  base::DictValue out;
  out.Set("x", main ? main->scroll_x : 0);
  out.Set("y", main ? main->scroll_y : 0);
  out.Set("width", main ? main->scroll_width : 0);
  out.Set("height", main ? main->scroll_height : 0);
  return out;
}

}  // namespace

base::DictValue PageModel(const ContentTree& tree,
                          const std::vector<FrameDetails>& details,
                          const PageContext& context) {
  const mojom::FrameDetails* main = details[0].frame.get();
  NodeContext node_context;
  node_context.dpr = context.dpr > 0 ? context.dpr : 1.0;
  node_context.scroll_x = main ? main->scroll_x : 0;
  node_context.scroll_y = main ? main->scroll_y : 0;
  base::ListValue nodes;
  bool truncated = false;
  for (const TreeNode& node : tree.nodes) {
    if (!node.actionable && !context.all_nodes) {
      continue;
    }
    if (nodes.size() >= context.max_nodes) {
      truncated = true;
      break;
    }
    const auto& known = details[node.frame].nodes;
    const auto found = known.find(node.dom_node_id);
    node_context.focused =
        node.dom_node_id == tree.focused_dom_node_id &&
        tree.frames[node.frame].document_token == tree.focused_document_token;
    const auto label = tree.labels.find({node.frame, node.dom_node_id});
    node_context.label = label == tree.labels.end() ? nullptr : &label->second;
    nodes.Append(NodeModel(node,
                           found == known.end() ? nullptr : found->second.get(),
                           node_context));
  }
  base::DictValue viewport;
  viewport.Set("width", context.viewport_width);
  viewport.Set("height", context.viewport_height);
  viewport.Set("dpr", node_context.dpr);
  base::DictValue page;
  page.Set("schema", "lbt/1");
  page.Set("url", context.url);
  page.Set("title", context.title);
  page.Set("revision", base::saturated_cast<int>(context.revision));
  page.Set("viewport", std::move(viewport));
  page.Set("scroll", Scroll(main));
  page.Set("frames", Frames(tree, details));
  page.Set("nodes", std::move(nodes));
  page.Set("truncated", truncated);
  return page;
}

}  // namespace luzarix::tracer
