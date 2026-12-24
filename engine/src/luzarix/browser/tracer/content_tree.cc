// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/tracer/content_tree.h"

#include <limits>

#include "base/no_destructor.h"
#include "base/strings/string_util.h"
#include "luzarix/core/tracer/roles.h"
#include "luzarix/core/tracer/text.h"

namespace luzarix::tracer {

namespace {

namespace proto = optimization_guide::proto;

constexpr size_t kMaxTextChars = 1000;
// Text gathered under a node stops growing here (bytes, before collapsing).
constexpr size_t kMaxGatheredBytes = 4096;

bool IsActionable(const proto::ContentAttributes& attributes) {
  if (attributes.has_form_control_data() || attributes.has_anchor_data()) {
    return true;
  }
  if (!attributes.has_interaction_info()) {
    return false;
  }
  const proto::InteractionInfo& info = attributes.interaction_info();
  return info.is_clickable() || info.is_editable() || info.is_focusable();
}

bool IsPassword(const proto::ContentAttributes& attributes) {
  return attributes.has_form_control_data() &&
         attributes.form_control_data().form_control_type() ==
             proto::FORM_CONTROL_TYPE_INPUT_PASSWORD;
}

class Flattener {
 public:
  Flattener(ContentTree& tree, TreeContent content)
      : tree_(tree), runs_(content == TreeContent::kTextRuns) {}

  int AddFrame(const proto::FrameData& data, int parent, int owner) {
    TreeFrame frame;
    frame.parent = parent;
    frame.owner_dom_node_id = owner;
    frame.url = data.url();
    frame.origin = data.security_origin().value();
    frame.document_token = data.document_identifier().serialized_token();
    tree_.frames.push_back(std::move(frame));
    return static_cast<int>(tree_.frames.size()) - 1;
  }

  // Visits |node| of |frame|; returns the text under it.
  std::string Visit(const proto::ContentNode& node, int frame, int holder) {
    const proto::ContentAttributes& attributes = node.content_attributes();
    if (attributes.has_text_data()) {
      if (runs_) {
        AddRun(attributes, frame, holder);
      }
      return attributes.text_data().text_content();
    }
    const bool keep =
        !runs_ && attributes.has_common_ancestor_dom_node_id() &&
        attributes.attribute_type() != proto::CONTENT_ATTRIBUTE_ROOT;
    const size_t index = tree_.nodes.size();
    if (keep) {
      tree_.nodes.push_back({&attributes, frame,
                             attributes.common_ancestor_dom_node_id(), "",
                             IsActionable(attributes)});
    }
    if (runs_ && IsPassword(attributes)) {
      return "";
    }
    int child_frame = frame;
    if (attributes.has_iframe_data()) {
      if (!attributes.iframe_data().has_frame_data()) {
        ++tree_.redacted_frames;
        return "";
      }
      child_frame = AddFrame(attributes.iframe_data().frame_data(), frame,
                             attributes.common_ancestor_dom_node_id());
    }
    std::string text;
    for (const proto::ContentNode& child : node.children_nodes()) {
      const std::string child_text =
          Visit(child, child_frame,
                attributes.has_common_ancestor_dom_node_id()
                    ? attributes.common_ancestor_dom_node_id()
                    : holder);
      if (!child_text.empty() && text.size() < kMaxGatheredBytes) {
        text += text.empty() ? child_text : " " + child_text;
      }
    }
    if (child_frame != frame) {
      text.clear();  // A frame's text stays in that frame.
    }
    if (keep) {
      tree_.nodes[index].begin = index;
      tree_.nodes[index].end = tree_.nodes.size();
      tree_.nodes[index].text = core::CollapseWhitespace(text, kMaxTextChars);
      if (attributes.has_label_for_dom_node_id()) {
        tree_.labels[{frame, attributes.label_for_dom_node_id()}] =
            tree_.nodes[index].text;
      }
    }
    return text;
  }

 private:
  // |holder|: the nearest element, for text without a DOM node of its own.
  void AddRun(const proto::ContentAttributes& attributes,
              int frame,
              int holder) {
    TreeNode run{&attributes, frame,
                 attributes.has_common_ancestor_dom_node_id()
                     ? attributes.common_ancestor_dom_node_id()
                     : holder};
    run.text = core::CollapseWhitespace(attributes.text_data().text_content(),
                                        std::numeric_limits<size_t>::max());
    run.text_run = true;
    if (!run.text.empty()) {
      run.begin = tree_.nodes.size();
      run.end = run.begin + 1;
      tree_.nodes.push_back(std::move(run));
    }
  }

  ContentTree& tree_;
  const bool runs_;
};

}  // namespace

ContentTree FlattenPageContent(const proto::AnnotatedPageContent& page,
                               TreeContent content) {
  ContentTree tree;
  Flattener flattener(tree, content);
  flattener.AddFrame(page.main_frame_data(), -1, 0);
  flattener.Visit(page.root_node(), 0, 0);
  tree.focused_dom_node_id = page.page_interaction_info().focused_node_id();
  tree.focused_document_token =
      page.page_interaction_info().focused_frame().serialized_token();
  return tree;
}

TreeNode BareNode(int frame, int dom_node_id) {
  static const base::NoDestructor<proto::ContentAttributes> kNothing;
  return {kNothing.get(), frame, dom_node_id};
}

std::string AriaRoleOf(const proto::ContentAttributes& attributes) {
  if (!attributes.has_aria_role()) {
    return "";
  }
  std::string name =
      base::ToLowerASCII(proto::AXRole_Name(attributes.aria_role()));
  constexpr std::string_view kPrefix = "ax_role_";
  if (name.starts_with(kPrefix)) {
    name = name.substr(kPrefix.size());
  }
  return core::AriaRoleOfChromiumRole(name);
}

}  // namespace luzarix::tracer
