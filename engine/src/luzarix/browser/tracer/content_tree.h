// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_TRACER_CONTENT_TREE_H_
#define LUZARIX_BROWSER_TRACER_CONTENT_TREE_H_

#include <map>
#include <string>
#include <utility>
#include <vector>

#include "components/optimization_guide/proto/features/common_quality_data.pb.h"

// The tracer reads Chromium's Annotated Page Content (APC); this file is the
// adapter that knows its proto, so that a change of APC touches one place.
namespace luzarix::tracer {

struct TreeFrame {
  int parent = -1;
  // DOM node id of the <iframe> in the parent frame (0 for the main frame).
  int owner_dom_node_id = 0;
  std::string url;
  std::string origin;
  // The frame's document in AIPageContentResult::document_identifiers.
  std::string document_token;
};

struct TreeNode {
  const optimization_guide::proto::ContentAttributes* attributes = nullptr;
  int frame = 0;
  int dom_node_id = 0;
  // The node's text: its text descendants, whitespace collapsed, cut.
  std::string text;
  // A control, a link, or anything clickable, editable or focusable.
  bool actionable = false;
};

struct ContentTree {
  std::vector<TreeFrame> frames;
  // Element nodes in document order, frame by frame as they nest.
  std::vector<TreeNode> nodes;
  int focused_dom_node_id = 0;
  std::string focused_document_token;
  // Frames whose content APC withheld (redacted).
  int redacted_frames = 0;
  // Text of the <label> of a control, by (frame, control's DOM node id).
  std::map<std::pair<int, int>, std::string> labels;
};

// Flattens |page|; the result points into |page|, which must outlive it.
ContentTree FlattenPageContent(
    const optimization_guide::proto::AnnotatedPageContent& page);

// The lbt/1 role of a node's Chromium accessibility role; empty when none.
std::string AriaRoleOf(const optimization_guide::proto::ContentAttributes& attributes);

}  // namespace luzarix::tracer

#endif  // LUZARIX_BROWSER_TRACER_CONTENT_TREE_H_
