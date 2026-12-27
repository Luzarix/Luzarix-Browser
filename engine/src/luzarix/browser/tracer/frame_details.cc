// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/tracer/frame_details.h"

#include <memory>
#include <utility>

#include "base/functional/bind.h"
#include "base/memory/weak_ptr.h"
#include "content/public/browser/render_frame_host.h"
#include "luzarix/browser/tracer/frame_answers.h"
#include "mojo/public/cpp/bindings/associated_remote.h"
#include "mojo/public/cpp/bindings/callback_helpers.h"
#include "third_party/blink/public/common/associated_interfaces/associated_interface_provider.h"

namespace luzarix::tracer {

namespace {

// The answers of the frames' helpers so far; owned by the callback that runs
// once all came.
struct Answers {
  std::vector<std::unique_ptr<mojo::AssociatedRemote<mojom::TracerAgent>>>
      remotes;
  std::vector<FrameDetails> by_frame;
  base::WeakPtrFactory<Answers> weak{this};
};

void OnAnswer(base::WeakPtr<Answers> answers,
              size_t index,
              base::OnceClosure answered,
              std::vector<mojom::NodeDetailsPtr> nodes,
              mojom::FrameDetailsPtr frame) {
  if (!answers) {
    return;
  }
  FrameDetails& details = answers->by_frame[index];
  for (mojom::NodeDetailsPtr& node : nodes) {
    const int id = node->dom_node_id;
    details.nodes[id] = std::move(node);
  }
  details.frame = std::move(frame);
  std::move(answered).Run();
}

void OnAll(std::unique_ptr<Answers> answers, FrameDetailsCallback done) {
  // Whoever still owes an answer is no longer listened to.
  answers->weak.InvalidateWeakPtrs();
  std::move(done).Run(std::move(answers->by_frame));
}

}  // namespace

content::RenderFrameHost* FrameOf(
    const ContentTree& tree,
    const base::flat_map<std::string, content::WeakDocumentPtr>& documents,
    size_t index) {
  const auto document = documents.find(tree.frames[index].document_token);
  content::RenderFrameHost* frame =
      document == documents.end() ? nullptr
                                  : document->second.AsRenderFrameHostIfValid();
  // One that is just being replaced has no helper any more.
  return frame && frame->IsActive() ? frame : nullptr;
}

void CollectFrameDetails(
    content::WebContents* page,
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
  auto owned = std::make_unique<Answers>();
  owned->by_frame.resize(tree.frames.size());
  const base::WeakPtr<Answers> answers = owned->weak.GetWeakPtr();
  auto* waiting = new FrameAnswers(
      page, base::BindOnce(&OnAll, std::move(owned), std::move(done)));
  for (size_t index = 0; index < tree.frames.size(); ++index) {
    content::RenderFrameHost* frame = FrameOf(tree, documents, index);
    if (!frame) {
      continue;
    }
    auto remote =
        std::make_unique<mojo::AssociatedRemote<mojom::TracerAgent>>();
    frame->GetRemoteAssociatedInterfaces()->GetInterface(remote.get());
    mojom::TracerAgent* agent = remote->get();
    answers->remotes.push_back(std::move(remote));
    agent->DescribeNodes(
        std::move(ids[index]), with_selectors,
        mojo::WrapCallbackWithDefaultInvokeIfNotRun(
            base::BindOnce(&OnAnswer, answers, index, waiting->Expect(*frame)),
            std::vector<mojom::NodeDetailsPtr>(), mojom::FrameDetailsPtr()));
  }
  waiting->AllAsked();
}

}  // namespace luzarix::tracer
