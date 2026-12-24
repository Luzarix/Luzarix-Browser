// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_RENDERER_TRACER_TRACER_AGENT_H_
#define LUZARIX_RENDERER_TRACER_TRACER_AGENT_H_

#include <cstdint>
#include <map>
#include <memory>
#include <vector>

#include "content/public/renderer/render_frame_observer.h"
#include "luzarix/common/mojom/tracer.mojom.h"
#include "luzarix/renderer/tracer/change_watch.h"
#include "mojo/public/cpp/bindings/associated_receiver.h"
#include "mojo/public/cpp/bindings/pending_associated_receiver.h"
#include "mojo/public/cpp/bindings/pending_remote.h"

namespace luzarix::renderer {

// The tracer's helper in one render frame: what Chromium's page content
// extraction leaves out about the nodes it reports (tag, attributes, shadow
// tree, selectors) and the frame's scroll state. C++ only: no script runs, the
// DOM never changes. Lives as long as its frame.
class TracerAgent : public content::RenderFrameObserver,
                    public mojom::TracerAgent {
 public:
  explicit TracerAgent(content::RenderFrame* render_frame);
  TracerAgent(const TracerAgent&) = delete;
  TracerAgent& operator=(const TracerAgent&) = delete;
  ~TracerAgent() override;

 private:
  void Bind(mojo::PendingAssociatedReceiver<mojom::TracerAgent> receiver);

  // content::RenderFrameObserver:
  void OnDestruct() override;

  // mojom::TracerAgent:
  void DescribeNodes(const std::vector<int32_t>& dom_node_ids,
                     bool with_selectors,
                     DescribeNodesCallback callback) override;
  void FindElements(bool xpath,
                    const std::string& expression,
                    uint32_t limit,
                    FindElementsCallback callback) override;
  void Watch(uint32_t interval_ms,
             mojo::PendingRemote<mojom::ChangeListener> listener) override;

  void Unwatch(int id);

  mojo::AssociatedReceiver<mojom::TracerAgent> receiver_{this};
  int next_watch_ = 1;
  std::map<int, std::unique_ptr<ChangeWatch>> watches_;
};

}  // namespace luzarix::renderer

#endif  // LUZARIX_RENDERER_TRACER_TRACER_AGENT_H_
