// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_TRACER_FRAME_DETAILS_H_
#define LUZARIX_BROWSER_TRACER_FRAME_DETAILS_H_

#include <map>
#include <string>
#include <vector>

#include "base/containers/flat_map.h"
#include "base/functional/callback.h"
#include "content/public/browser/weak_document_ptr.h"
#include "luzarix/browser/tracer/content_tree.h"
#include "luzarix/common/mojom/tracer.mojom.h"

namespace content {
class RenderFrameHost;
class WebContents;
}  // namespace content

namespace luzarix::tracer {

// What the tracer helper of one frame told: details by DOM node id and the
// frame's scroll state (null when the frame did not answer).
struct FrameDetails {
  std::map<int, mojom::NodeDetailsPtr> nodes;
  mojom::FrameDetailsPtr frame;
};

using FrameDetailsCallback =
    base::OnceCallback<void(std::vector<FrameDetails> by_frame)>;

// The live frame behind tree.frames[|index|]; null when it went away.
content::RenderFrameHost* FrameOf(
    const ContentTree& tree,
    const base::flat_map<std::string, content::WeakDocumentPtr>& documents,
    size_t index);

// Asks the tracer helper of every frame of |tree|, the page's (found through
// |documents|), for the details of its nodes — only the actionable ones when
// |actionable_only| — and runs |done| with one entry per frame of |tree|; that
// of a frame that went away or does not answer is empty (FrameAnswers).
void CollectFrameDetails(
    content::WebContents* page,
    const ContentTree& tree,
    const base::flat_map<std::string, content::WeakDocumentPtr>& documents,
    bool actionable_only,
    bool with_selectors,
    FrameDetailsCallback done);

}  // namespace luzarix::tracer

#endif  // LUZARIX_BROWSER_TRACER_FRAME_DETAILS_H_
