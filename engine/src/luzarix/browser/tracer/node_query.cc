// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/tracer/node_query.h"

#include <limits>
#include <map>
#include <utility>

#include "base/i18n/case_conversion.h"
#include "base/strings/string_number_conversions.h"
#include "base/strings/string_split.h"
#include "base/strings/utf_string_conversions.h"
#include "luzarix/core/tracer/text.h"

namespace luzarix::tracer {

namespace {

// Lowercase with single spaces: how text is compared.
std::u16string Plain(const std::string& text) {
  return base::i18n::ToLower(base::UTF8ToUTF16(
      core::CollapseWhitespace(text, std::numeric_limits<size_t>::max())));
}

bool Matches(const std::string* candidate,
             const std::u16string& wanted,
             bool exact) {
  if (!candidate) {
    return false;
  }
  const std::u16string plain = Plain(*candidate);
  if (plain.empty()) {
    return false;
  }
  return exact ? plain == wanted : plain.find(wanted) != std::u16string::npos;
}

// How a node answers a query.
enum class Match { kNone, kByText, kSurely };

Match MatchOf(const base::DictValue& node,
              const NodeQuery& query,
              const std::u16string& wanted) {
  const std::string* name = node.FindString("name");
  if (query.kind == NodeQuery::Kind::kRole) {
    const std::string* role = node.FindString("role");
    const bool found = role && *role == query.value &&
                       (!query.name || Matches(name, wanted, false));
    return found ? Match::kSurely : Match::kNone;
  }
  if (Matches(name, wanted, query.exact)) {
    return Match::kSurely;
  }
  return Matches(node.FindString("text"), wanted, query.exact) ? Match::kByText
                                                               : Match::kNone;
}

}  // namespace

std::optional<NodeQuery> ParseNodeQuery(const base::DictValue& query) {
  NodeQuery out;
  if (const std::string* css = query.FindString("css")) {
    out.kind = NodeQuery::Kind::kCss;
    out.value = *css;
  } else if (const std::string* xpath = query.FindString("xpath")) {
    out.kind = NodeQuery::Kind::kXpath;
    out.value = *xpath;
  } else if (const base::DictValue* text = query.FindDict("text")) {
    const std::string* wanted = text->FindString("text");
    out.kind = NodeQuery::Kind::kText;
    out.value = wanted ? *wanted : "";
    out.exact = text->FindBool("exact").value_or(false);
  } else if (const base::DictValue* role = query.FindDict("role")) {
    const std::string* wanted = role->FindString("role");
    out.kind = NodeQuery::Kind::kRole;
    out.value = wanted ? *wanted : "";
    if (const std::string* name = role->FindString("name")) {
      out.name = *name;
    }
  }
  if (out.value.empty()) {
    return std::nullopt;
  }
  return out;
}

std::optional<NodeId> ParseNodeRef(std::string_view ref) {
  const std::optional<std::pair<std::string_view, std::string_view>> parts =
      base::SplitStringOnce(ref, ':');
  NodeId id;
  if (!parts || !parts->first.starts_with("f") ||
      !parts->second.starts_with("n") ||
      !base::StringToInt(parts->first.substr(1), &id.frame) ||
      !base::StringToInt(parts->second.substr(1), &id.dom_node_id) ||
      id.frame < 0) {
    return std::nullopt;
  }
  return id;
}

std::vector<TreeNode> NodesAt(const ContentTree& tree, NodeId id, bool whole) {
  for (const TreeNode& node : tree.nodes) {
    if (node.frame == id.frame && node.dom_node_id == id.dom_node_id) {
      const auto first = tree.nodes.begin() + node.begin;
      return std::vector<TreeNode>(
          first, whole ? tree.nodes.begin() + node.end : first + 1);
    }
  }
  if (static_cast<size_t>(id.frame) >= tree.frames.size()) {
    return {};
  }
  return {BareNode(id.frame, id.dom_node_id)};
}

std::vector<TreeNode> MatchingNodes(const ContentTree& tree,
                                    const base::ListValue& model,
                                    const NodeQuery& query,
                                    size_t limit) {
  const std::u16string wanted =
      Plain(query.kind == NodeQuery::Kind::kRole ? query.name.value_or("")
                                                 : query.value);
  std::vector<Match> matches;
  for (const base::Value& node : model) {
    matches.push_back(MatchOf(node.GetDict(), query, wanted));
  }
  // From the end: a node's descendants are decided before it.
  size_t next_found = std::numeric_limits<size_t>::max();
  for (size_t index = matches.size(); index-- > 0;) {
    if (matches[index] == Match::kByText &&
        next_found < tree.nodes[index].end) {
      matches[index] = Match::kNone;
    }
    if (matches[index] != Match::kNone) {
      next_found = index;
    }
  }
  std::vector<TreeNode> out;
  for (size_t index = 0; index < matches.size() && out.size() < limit;
       ++index) {
    if (matches[index] != Match::kNone) {
      out.push_back(tree.nodes[index]);
    }
  }
  return out;
}

std::vector<TreeNode> FoundNodes(
    const ContentTree& tree,
    const std::vector<std::vector<int32_t>>& ids_by_frame,
    size_t limit) {
  std::map<std::pair<int, int>, const TreeNode*> known;
  for (const TreeNode& node : tree.nodes) {
    known.emplace(std::pair(node.frame, node.dom_node_id), &node);
  }
  std::vector<TreeNode> out;
  for (size_t frame = 0; frame < ids_by_frame.size(); ++frame) {
    for (int32_t id : ids_by_frame[frame]) {
      if (out.size() >= limit) {
        return out;
      }
      const int index = static_cast<int>(frame);
      const auto node = known.find({index, id});
      out.push_back(node == known.end() ? BareNode(index, id) : *node->second);
    }
  }
  return out;
}

}  // namespace luzarix::tracer
