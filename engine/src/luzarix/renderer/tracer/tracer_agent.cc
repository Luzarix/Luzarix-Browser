// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/renderer/tracer/tracer_agent.h"

#include <string>
#include <utility>

#include "base/functional/bind.h"
#include "base/strings/string_util.h"
#include "base/time/time.h"
#include "content/public/renderer/render_frame.h"
#include "luzarix/core/tracer/text.h"
#include "luzarix/renderer/tracer/selectors.h"
#include "third_party/blink/public/common/associated_interfaces/associated_interface_registry.h"
#include "third_party/blink/public/web/web_document.h"
#include "third_party/blink/public/web/web_element.h"
#include "third_party/blink/public/web/web_local_frame.h"
#include "third_party/blink/public/web/web_node.h"
#include "third_party/blink/public/web/web_node_tree_info.h"

namespace luzarix::renderer {

namespace {

// Attribute values are cut like text (lbt/1).
constexpr size_t kMaxValueChars = 1000;

mojom::ShadowKind ShadowOf(const blink::WebNode& node) {
  switch (blink::GetShadowTreeKind(node)) {
    case blink::WebShadowTreeKind::kOpen:
      return mojom::ShadowKind::kOpen;
    case blink::WebShadowTreeKind::kClosed:
      return mojom::ShadowKind::kClosed;
    case blink::WebShadowTreeKind::kNone:
      return mojom::ShadowKind::kNone;
  }
}

mojom::NodeDetailsPtr Describe(const blink::WebNode& node,
                               bool with_selectors) {
  auto out = mojom::NodeDetails::New();
  out->dom_node_id = node.GetDomNodeId();
  out->shadow = ShadowOf(node);
  if (!node.IsElementNode()) {
    return out;
  }
  const blink::WebElement element = node.To<blink::WebElement>();
  out->tag = base::ToLowerASCII(element.TagName().Utf8());
  for (const auto& [name, value] : blink::GetElementAttributes(element)) {
    const std::string key = name.Utf8();
    if (core::IsReportedAttribute(key)) {
      out->attributes[key] =
          core::CollapseWhitespace(value.Utf8(), kMaxValueChars);
    }
  }
  if (with_selectors) {
    out->selectors = SelectorsOf(element);
  }
  return out;
}

}  // namespace

TracerAgent::TracerAgent(content::RenderFrame* render_frame)
    : content::RenderFrameObserver(render_frame) {
  render_frame->GetAssociatedInterfaceRegistry()
      ->AddInterface<mojom::TracerAgent>(
          base::BindRepeating(&TracerAgent::Bind, base::Unretained(this)));
}

TracerAgent::~TracerAgent() = default;

void TracerAgent::Bind(
    mojo::PendingAssociatedReceiver<mojom::TracerAgent> receiver) {
  receiver_.reset();
  receiver_.Bind(std::move(receiver));
}

void TracerAgent::OnDestruct() {
  delete this;
}

void TracerAgent::DescribeNodes(const std::vector<int32_t>& dom_node_ids,
                                bool with_selectors,
                                DescribeNodesCallback callback) {
  blink::WebLocalFrame* frame = render_frame()->GetWebFrame();
  const blink::WebDocument document = frame->GetDocument();
  std::vector<mojom::NodeDetailsPtr> nodes;
  for (int32_t id : dom_node_ids) {
    const blink::WebNode node = blink::WebNode::FromDomNodeId(id);
    if (!node.IsNull() && node.GetDocument() == document) {
      nodes.push_back(Describe(node, with_selectors));
    }
  }
  const gfx::PointF scroll = frame->GetScrollOffset();
  const gfx::Size size = frame->DocumentSize();
  std::move(callback).Run(
      std::move(nodes),
      mojom::FrameDetails::New(
          frame->AssignedName().Utf8(), static_cast<int32_t>(scroll.x()),
          static_cast<int32_t>(scroll.y()), size.width(), size.height()));
}

void TracerAgent::FindElements(bool xpath,
                               const std::string& expression,
                               uint32_t limit,
                               FindElementsCallback callback) {
  std::vector<int32_t> ids;
  const std::optional<std::vector<blink::WebElement>> found =
      blink::FindElements(render_frame()->GetWebFrame()->GetDocument(),
                          blink::WebString::FromUtf8(expression), xpath, limit);
  if (found) {
    for (const blink::WebElement& element : *found) {
      ids.push_back(element.GetDomNodeId());
    }
  }
  std::move(callback).Run(found.has_value(), std::move(ids));
}

void TracerAgent::Watch(uint32_t interval_ms,
                        mojo::PendingRemote<mojom::ChangeListener> listener) {
  const int id = next_watch_++;
  watches_[id] = std::make_unique<ChangeWatch>(
      *render_frame(), base::Milliseconds(interval_ms), std::move(listener),
      base::BindOnce(&TracerAgent::Unwatch, base::Unretained(this), id));
}

void TracerAgent::Unwatch(int id) {
  watches_.erase(id);
}

}  // namespace luzarix::renderer
