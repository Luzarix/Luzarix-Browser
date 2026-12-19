"""The anchored edits of `noise/client-rects.patch` (row 13): the profile's client-rect noise (off by default) in the
rectangles that Element.getClientRects() / getBoundingClientRect() and Range.getClientRects() /
getBoundingClientRect() return, never in layout or in Blink's own callers. Reading points of fingerprint-chromium 014
(BSD-3-Clause), edge noise of Fury 0033."""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "build"))
from anchored import include_after  # noqa: E402

PATCH = "luzarix/20-fingerprint/noise/client-rects.patch"

DOM = "third_party/blink/renderer/core/dom/"
OURS = "luzarix/renderer/fingerprint/noise/client_rects.h"
NOTE = "  // Luzarix: the profile's client-rect noise, in what is returned only (row 13).\n"
ELEMENT_RECTS = ("                                                     *element_layout_object);\n"
                 "  }\n"
                 "  return MakeGarbageCollected<DOMRectList>(rects);\n")
BINDING = "  SyncScrollAttemptHeuristic::DidAccessScrollOffset();\n  return GetBoundingClientRect();\n"
RANGE_RECTS = "  return MakeGarbageCollected<DOMRectList>(quads);\n"
RANGE_BOUNDS = "  return DOMRect::FromRectF(rect);\n"

EDITS = {
    DOM + "element.cc": [
        include_after(DOM + "element.h", OURS),
        (ELEMENT_RECTS,
         "                                                     *element_layout_object);\n"
         "  }\n" + NOTE +
         "  if (const LocalFrame* frame = GetDocument().GetFrame()) {\n"
         "    luzarix::fingerprint::NoiseClientRects(frame->LayoutZoomFactor(), rects);\n"
         "  }\n"
         "  return MakeGarbageCollected<DOMRectList>(rects);\n"),
        (BINDING,
         "  SyncScrollAttemptHeuristic::DidAccessScrollOffset();\n"
         "  GetDocument().UpdateStyleAndLayoutForNode(this,\n"
         "                                            DocumentUpdateReason::kJavaScript);\n"
         "  gfx::RectF rect = GetBoundingClientRectNoLifecycleUpdate();\n" + NOTE +
         "  if (const LocalFrame* frame = GetDocument().GetFrame()) {\n"
         "    rect = luzarix::fingerprint::NoisedClientRect(frame->LayoutZoomFactor(),\n"
         "                                                  rect);\n"
         "  }\n"
         "  return DOMRect::FromRectF(rect);\n"),
    ],
    DOM + "range.cc": [
        include_after(DOM + "range.h", OURS),
        (RANGE_RECTS,
         NOTE +
         "  if (const LocalFrame* frame = owner_document_->GetFrame()) {\n"
         "    luzarix::fingerprint::NoiseClientQuads(frame->LayoutZoomFactor(), quads);\n"
         "  }\n" + RANGE_RECTS),
        (RANGE_BOUNDS,
         NOTE +
         "  if (const LocalFrame* frame = owner_document_->GetFrame()) {\n"
         "    rect = luzarix::fingerprint::NoisedClientRect(frame->LayoutZoomFactor(),\n"
         "                                                  rect);\n"
         "  }\n" + RANGE_BOUNDS),
    ],
}
