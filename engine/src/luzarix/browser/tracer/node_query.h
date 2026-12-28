// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_TRACER_NODE_QUERY_H_
#define LUZARIX_BROWSER_TRACER_NODE_QUERY_H_

#include <cstdint>
#include <optional>
#include <string>
#include <string_view>
#include <vector>

#include "base/values.h"
#include "luzarix/browser/tracer/content_tree.h"

namespace luzarix::tracer {

// A query of docs/reference/tracer.md "Queries".
struct NodeQuery {
  enum class Kind { kCss, kXpath, kText, kRole };
  Kind kind = Kind::kCss;
  // The selector, the expression, the text or the role.
  std::string value;
  // Text: equal instead of contained.
  bool exact = false;
  // Role: the accessible name, when asked for.
  std::optional<std::string> name;

  // CSS and XPath are run in the frames; text and role on the page model.
  bool RunsInFrames() const {
    return kind == Kind::kCss || kind == Kind::kXpath;
  }
};

// Reads the lba/1 form of a query; nothing when it has none of the kinds.
std::optional<NodeQuery> ParseNodeQuery(const base::DictValue& query);

// A node reference `f<frame>:n<node>`.
struct NodeId {
  int frame = 0;
  int dom_node_id = 0;
};

std::optional<NodeId> ParseNodeRef(std::string_view ref);

// The node |id| names and, |whole|, everything in it. A node the extraction
// does not know comes alone and bare; a frame it does not know gives nothing.
std::vector<TreeNode> NodesAt(const ContentTree& tree, NodeId id, bool whole);

// The nodes of |tree| a text or role query finds: |model| is the full page
// model of the same tree, node by node. A text query leaves out a node that
// holds the text only through a node inside it that is found itself.
std::vector<TreeNode> MatchingNodes(const ContentTree& tree,
                                    const base::ListValue& model,
                                    const NodeQuery& query,
                                    size_t limit);

// The nodes a CSS or XPath query found in the frames, frame by frame; elements
// the extraction left out (without a box) are there too.
std::vector<TreeNode> FoundNodes(
    const ContentTree& tree,
    const std::vector<std::vector<int32_t>>& ids_by_frame,
    size_t limit);

}  // namespace luzarix::tracer

#endif  // LUZARIX_BROWSER_TRACER_NODE_QUERY_H_
