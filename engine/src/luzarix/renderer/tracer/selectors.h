// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_RENDERER_TRACER_SELECTORS_H_
#define LUZARIX_RENDERER_TRACER_SELECTORS_H_

#include <vector>

#include "luzarix/common/mojom/tracer.mojom.h"
#include "third_party/blink/public/web/web_element.h"

namespace luzarix::renderer {

// CSS and XPath selectors of |element|, best first, relative to the root of
// its tree (the document or its shadow root): its id, then data-testid, name
// and aria-label (checked unique with querySelectorAll), then the position
// path, which is unique by construction. The rules follow the precise
// selectors of the Workflow Builder tracer; no script runs.
std::vector<mojom::NodeSelectorPtr> SelectorsOf(const blink::WebElement& element);

}  // namespace luzarix::renderer

#endif  // LUZARIX_RENDERER_TRACER_SELECTORS_H_
