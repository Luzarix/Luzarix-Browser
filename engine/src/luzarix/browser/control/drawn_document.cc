// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/control/drawn_document.h"

#include <utility>

#include "base/functional/bind.h"
#include "base/functional/callback.h"
#include "content/public/browser/document_user_data.h"
#include "content/public/browser/render_frame_host.h"
#include "content/public/browser/weak_document_ptr.h"

namespace luzarix::control {

namespace {

// Kept with a document that has drawn.
class DrawnMark : public content::DocumentUserData<DrawnMark> {
 public:
  DrawnMark(const DrawnMark&) = delete;
  DrawnMark& operator=(const DrawnMark&) = delete;
  ~DrawnMark() override = default;

  base::TimeTicks since() const { return since_; }

 private:
  friend content::DocumentUserData<DrawnMark>;
  DOCUMENT_USER_DATA_KEY_DECL();

  explicit DrawnMark(content::RenderFrameHost* frame)
      : content::DocumentUserData<DrawnMark>(frame) {}

  const base::TimeTicks since_ = base::TimeTicks::Now();
};

DOCUMENT_USER_DATA_KEY_IMPL(DrawnMark);

void OnDrawing(content::WeakDocumentPtr document,
               base::OnceCallback<void(bool drawn)> done,
               bool drawn) {
  content::RenderFrameHost* const frame = document.AsRenderFrameHostIfValid();
  if (drawn && frame) {
    DrawnMark::CreateForCurrentDocument(frame);
  }
  std::move(done).Run(drawn && frame);
}

}  // namespace

std::optional<base::TimeTicks> DrawnSince(content::RenderFrameHost& frame) {
  const DrawnMark* const mark = DrawnMark::GetForCurrentDocument(&frame);
  return mark ? std::make_optional(mark->since()) : std::nullopt;
}

void WhenDrawn(content::RenderFrameHost& frame,
               base::OnceCallback<void(bool drawn)> done) {
  frame.InsertVisualStateCallback(
      base::BindOnce(&OnDrawing, frame.GetWeakDocumentPtr(), std::move(done)));
}

}  // namespace luzarix::control
