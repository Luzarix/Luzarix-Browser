// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/renderer/tracer/change_watch.h"

#include <utility>

#include "base/functional/bind.h"
#include "content/public/renderer/render_frame.h"
#include "third_party/blink/public/web/web_document.h"
#include "third_party/blink/public/web/web_local_frame.h"
#include "third_party/blink/public/web/web_node_tree_info.h"

namespace luzarix::renderer {

ChangeWatch::ChangeWatch(content::RenderFrame& frame,
                         base::TimeDelta interval,
                         mojo::PendingRemote<mojom::ChangeListener> listener,
                         base::OnceClosure gone)
    : frame_(frame), last_(Look()), listener_(std::move(listener)) {
  listener_.set_disconnect_handler(std::move(gone));
  timer_.Start(
      FROM_HERE, interval,
      base::BindRepeating(&ChangeWatch::Compare, base::Unretained(this)));
}

ChangeWatch::~ChangeWatch() = default;

ChangeWatch::State ChangeWatch::Look() const {
  const blink::WebLocalFrame* frame = frame_->GetWebFrame();
  const blink::DocumentVersions versions =
      blink::GetDocumentVersions(frame->GetDocument());
  return {versions.dom, versions.style, frame->GetScrollOffset()};
}

void ChangeWatch::Compare() {
  const State now = Look();
  if (now == last_) {
    return;
  }
  last_ = now;
  listener_->OnChanged();
}

}  // namespace luzarix::renderer
