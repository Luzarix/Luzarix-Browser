// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_TRACER_FRAME_FINDS_H_
#define LUZARIX_BROWSER_TRACER_FRAME_FINDS_H_

#include <cstdint>
#include <optional>
#include <string>
#include <vector>

#include "base/containers/flat_map.h"
#include "base/functional/callback.h"
#include "content/public/browser/weak_document_ptr.h"
#include "luzarix/browser/tracer/content_tree.h"

namespace content {
class WebContents;
}

namespace luzarix::tracer {

// DOM node ids per frame of the tree, in document order; nothing when the
// expression does not parse.
using FrameFindsCallback =
    base::OnceCallback<void(std::optional<std::vector<std::vector<int32_t>>>)>;

// Runs a CSS selector or an XPath expression in every frame of |tree|, the
// page's, in C++ (no script). A frame that goes away or does not answer finds
// nothing (FrameAnswers).
void FindInFrames(
    content::WebContents* page,
    const ContentTree& tree,
    const base::flat_map<std::string, content::WeakDocumentPtr>& documents,
    bool xpath,
    const std::string& expression,
    uint32_t limit,
    FrameFindsCallback done);

}  // namespace luzarix::tracer

#endif  // LUZARIX_BROWSER_TRACER_FRAME_FINDS_H_
