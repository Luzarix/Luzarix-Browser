// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/tracer/snapshot.h"

#include <memory>
#include <utility>
#include <vector>

#include "base/functional/bind.h"
#include "base/logging.h"
#include "base/memory/weak_ptr.h"
#include "base/strings/utf_string_conversions.h"
#include "base/time/time.h"
#include "components/optimization_guide/content/browser/page_content_proto_provider.h"
#include "content/public/browser/render_widget_host_view.h"
#include "content/public/browser/web_contents.h"
#include "luzarix/browser/tracer/content_tree.h"
#include "luzarix/browser/tracer/frame_details.h"
#include "luzarix/browser/tracer/page_model.h"
#include "third_party/blink/public/mojom/content_extraction/ai_page_content.mojom.h"

namespace luzarix::tracer {

namespace {

struct Pending {
  base::WeakPtr<content::WebContents> contents;
  SnapshotRequest request;
  SnapshotCallback done;
  base::TimeTicks started;
  base::TimeTicks extracted;
  optimization_guide::AIPageContentResult content;
  ContentTree tree;
};

void OnDetails(std::unique_ptr<Pending> pending,
               std::vector<FrameDetails> details) {
  const base::TimeTicks described = base::TimeTicks::Now();
  content::WebContents* contents = pending->contents.get();
  if (!contents) {
    std::move(pending->done).Run(std::nullopt);
    return;
  }
  PageContext context;
  context.url = contents->GetLastCommittedURL().spec();
  context.title = base::UTF16ToUTF8(contents->GetTitle());
  context.revision = pending->request.revision;
  context.all_nodes = pending->request.scope == Scope::kFull;
  if (content::RenderWidgetHostView* view = contents->GetRenderWidgetHostView()) {
    context.dpr = view->GetDeviceScaleFactor();
    context.viewport_width = view->GetVisibleViewportSize().width();
    context.viewport_height = view->GetVisibleViewportSize().height();
  }
  Snapshot snapshot;
  snapshot.model = PageModel(pending->tree, details, context);
  snapshot.extraction = pending->extracted - pending->started;
  snapshot.details = described - pending->extracted;
  snapshot.build = base::TimeTicks::Now() - described;
  snapshot.redacted_frames = pending->tree.redacted_frames;
  std::move(pending->done).Run(std::move(snapshot));
}

void OnContent(std::unique_ptr<Pending> pending,
               optimization_guide::AIPageContentResultOrError result) {
  if (!result.has_value() || !pending->contents) {
    LOG(ERROR) << "luzarix tracer: no page content"
               << (result.has_value() ? "" : ": " + result.error().message);
    std::move(pending->done).Run(std::nullopt);
    return;
  }
  pending->extracted = base::TimeTicks::Now();
  pending->content = std::move(*result);
  pending->tree = FlattenPageContent(pending->content.proto);
  Pending* raw = pending.get();
  CollectFrameDetails(raw->tree, raw->content.document_identifiers,
                      raw->request.scope == Scope::kInteractive,
                      raw->request.with_selectors,
                      base::BindOnce(&OnDetails, std::move(pending)));
}

}  // namespace

void TakeSnapshot(content::WebContents* contents,
                  const SnapshotRequest& request,
                  SnapshotCallback done) {
  auto pending = std::make_unique<Pending>();
  pending->contents = contents->GetWeakPtr();
  pending->request = request;
  pending->done = std::move(done);
  pending->started = base::TimeTicks::Now();
  optimization_guide::GetAIPageContent(
      contents, optimization_guide::ActionableAIPageContentOptions(true),
      base::BindOnce(&OnContent, std::move(pending)));
}

}  // namespace luzarix::tracer
