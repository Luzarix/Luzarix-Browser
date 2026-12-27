// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/tracer/frame_finds.h"

#include <memory>
#include <utility>

#include "base/functional/bind.h"
#include "base/memory/weak_ptr.h"
#include "content/public/browser/render_frame_host.h"
#include "luzarix/browser/tracer/frame_answers.h"
#include "luzarix/browser/tracer/frame_details.h"
#include "luzarix/common/mojom/tracer.mojom.h"
#include "mojo/public/cpp/bindings/associated_remote.h"
#include "mojo/public/cpp/bindings/callback_helpers.h"
#include "third_party/blink/public/common/associated_interfaces/associated_interface_provider.h"

namespace luzarix::tracer {

namespace {

// The answers so far; owned by the callback that runs once all came.
struct Finds {
  std::vector<std::unique_ptr<mojo::AssociatedRemote<mojom::TracerAgent>>>
      remotes;
  std::vector<std::vector<int32_t>> by_frame;
  bool valid = true;
  base::WeakPtrFactory<Finds> weak{this};
};

void OnFound(base::WeakPtr<Finds> finds,
             size_t frame,
             base::OnceClosure answered,
             bool valid,
             const std::vector<int32_t>& ids) {
  if (!finds) {
    return;
  }
  finds->valid = finds->valid && valid;
  finds->by_frame[frame] = ids;
  std::move(answered).Run();
}

void OnAll(std::unique_ptr<Finds> finds, FrameFindsCallback done) {
  // Whoever still owes an answer is no longer listened to.
  finds->weak.InvalidateWeakPtrs();
  if (!finds->valid) {
    std::move(done).Run(std::nullopt);
    return;
  }
  std::move(done).Run(std::move(finds->by_frame));
}

}  // namespace

void FindInFrames(
    content::WebContents* page,
    const ContentTree& tree,
    const base::flat_map<std::string, content::WeakDocumentPtr>& documents,
    bool xpath,
    const std::string& expression,
    uint32_t limit,
    FrameFindsCallback done) {
  const size_t frames = tree.frames.size();
  auto owned = std::make_unique<Finds>();
  owned->by_frame.resize(frames);
  const base::WeakPtr<Finds> finds = owned->weak.GetWeakPtr();
  auto* waiting = new FrameAnswers(
      page, base::BindOnce(&OnAll, std::move(owned), std::move(done)));
  for (size_t index = 0; index < frames; ++index) {
    content::RenderFrameHost* frame = FrameOf(tree, documents, index);
    if (!frame) {
      continue;
    }
    auto remote =
        std::make_unique<mojo::AssociatedRemote<mojom::TracerAgent>>();
    frame->GetRemoteAssociatedInterfaces()->GetInterface(remote.get());
    mojom::TracerAgent* agent = remote->get();
    finds->remotes.push_back(std::move(remote));
    agent->FindElements(
        xpath, expression, limit,
        mojo::WrapCallbackWithDefaultInvokeIfNotRun(
            base::BindOnce(&OnFound, finds, index, waiting->Expect(*frame)),
            true, std::vector<int32_t>()));
  }
  waiting->AllAsked();
}

}  // namespace luzarix::tracer
