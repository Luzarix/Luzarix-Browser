// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/tracer/frame_details.h"

#include <memory>
#include <utility>

#include "base/functional/bind.h"
#include "base/memory/ref_counted.h"
#include "content/public/browser/render_frame_host.h"
#include "mojo/public/cpp/bindings/associated_remote.h"
#include "mojo/public/cpp/bindings/callback_helpers.h"
#include "third_party/blink/public/common/associated_interfaces/associated_interface_provider.h"

namespace luzarix::tracer {

namespace {

// Gathers the answers of the frames' helpers; runs the callback once all
// answered (a frame that goes away answers with nothing).
class Collector : public base::RefCounted<Collector> {
 public:
  Collector(size_t frames, FrameDetailsCallback done)
      : results_(frames), done_(std::move(done)) {}
  Collector(const Collector&) = delete;
  Collector& operator=(const Collector&) = delete;

  void Ask(size_t index,
           content::RenderFrameHost* frame,
           std::vector<int32_t> ids,
           bool with_selectors) {
    auto remote =
        std::make_unique<mojo::AssociatedRemote<mojom::TracerAgent>>();
    frame->GetRemoteAssociatedInterfaces()->GetInterface(remote.get());
    ++pending_;
    (*remote)->DescribeNodes(
        std::move(ids), with_selectors,
        mojo::WrapCallbackWithDefaultInvokeIfNotRun(
            base::BindOnce(&Collector::OnAnswer, base::WrapRefCounted(this),
                           index),
            std::vector<mojom::NodeDetailsPtr>(), mojom::FrameDetailsPtr()));
    remotes_.push_back(std::move(remote));
  }

  // All questions are asked.
  void Asked() {
    asked_ = true;
    MaybeDone();
  }

 private:
  friend class base::RefCounted<Collector>;
  ~Collector() = default;

  void OnAnswer(size_t index,
                std::vector<mojom::NodeDetailsPtr> nodes,
                mojom::FrameDetailsPtr frame) {
    for (mojom::NodeDetailsPtr& node : nodes) {
      const int id = node->dom_node_id;
      results_[index].nodes[id] = std::move(node);
    }
    results_[index].frame = std::move(frame);
    --pending_;
    MaybeDone();
  }

  void MaybeDone() {
    if (asked_ && pending_ == 0 && done_) {
      remotes_.clear();
      std::move(done_).Run(std::move(results_));
    }
  }

  std::vector<FrameDetails> results_;
  FrameDetailsCallback done_;
  std::vector<std::unique_ptr<mojo::AssociatedRemote<mojom::TracerAgent>>>
      remotes_;
  int pending_ = 0;
  bool asked_ = false;
};

}  // namespace

content::RenderFrameHost* FrameOf(
    const ContentTree& tree,
    const base::flat_map<std::string, content::WeakDocumentPtr>& documents,
    size_t index) {
  const auto document = documents.find(tree.frames[index].document_token);
  return document == documents.end()
             ? nullptr
             : document->second.AsRenderFrameHostIfValid();
}

void CollectFrameDetails(
    const ContentTree& tree,
    const base::flat_map<std::string, content::WeakDocumentPtr>& documents,
    bool actionable_only,
    bool with_selectors,
    FrameDetailsCallback done) {
  std::vector<std::vector<int32_t>> ids(tree.frames.size());
  for (const TreeNode& node : tree.nodes) {
    if (node.actionable || !actionable_only) {
      ids[node.frame].push_back(node.dom_node_id);
    }
  }
  auto collector =
      base::MakeRefCounted<Collector>(tree.frames.size(), std::move(done));
  for (size_t index = 0; index < tree.frames.size(); ++index) {
    if (content::RenderFrameHost* frame = FrameOf(tree, documents, index)) {
      collector->Ask(index, frame, std::move(ids[index]), with_selectors);
    }
  }
  collector->Asked();
}

}  // namespace luzarix::tracer
