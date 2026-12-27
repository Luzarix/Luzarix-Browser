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
#include "luzarix/browser/tracer/frame_finds.h"
#include "luzarix/browser/tracer/node_choice.h"
#include "luzarix/browser/tracer/node_query.h"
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
  NodeAction action;
};

PageContext ContextOf(content::WebContents& contents,
                      const SnapshotRequest& request) {
  PageContext context;
  context.url = contents.GetLastCommittedURL().spec();
  context.title = base::UTF16ToUTF8(contents.GetTitle());
  context.revision = request.revision;
  context.all_nodes = request.scope != Scope::kInteractive;
  context.max_nodes = request.max_nodes;
  if (content::RenderWidgetHostView* view =
          contents.GetRenderWidgetHostView()) {
    context.dpr = view->GetDeviceScaleFactor();
    context.viewport_width = view->GetVisibleViewportSize().width();
    context.viewport_height = view->GetVisibleViewportSize().height();
  }
  return context;
}

// Device pixels per CSS pixel of the page.
float DensityOf(content::WebContents& contents) {
  content::RenderWidgetHostView* view = contents.GetRenderWidgetHostView();
  return view && view->GetDeviceScaleFactor() > 0 ? view->GetDeviceScaleFactor()
                                                  : 1.0f;
}

// Goes on with |nodes| of the tree only.
void Keep(Pending& pending, std::vector<TreeNode> nodes) {
  pending.action =
      KeepNodes(pending.tree, std::move(nodes), DensityOf(*pending.contents));
}

void Fail(std::unique_ptr<Pending> pending, SnapshotProblem problem) {
  std::move(pending->done).Run(base::unexpected(problem));
}

void OnDetails(std::unique_ptr<Pending> pending,
               std::vector<FrameDetails> details) {
  const base::TimeTicks described = base::TimeTicks::Now();
  content::WebContents* contents = pending->contents.get();
  if (!contents) {
    Fail(std::move(pending), SnapshotProblem::kNoContent);
    return;
  }
  if (!details[0].frame) {
    Fail(std::move(pending), SnapshotProblem::kNoAnswer);
    return;
  }
  const std::optional<NodeId>& root = pending->request.root;
  if (root && !details[root->frame].nodes.contains(root->dom_node_id)) {
    Fail(std::move(pending), SnapshotProblem::kNoSuchNode);
    return;
  }
  Snapshot snapshot;
  snapshot.action = std::move(pending->action);
  snapshot.model =
      PageModel(pending->tree, details, ContextOf(*contents, pending->request));
  snapshot.extraction = pending->extracted - pending->started;
  snapshot.details = described - pending->extracted;
  snapshot.build = base::TimeTicks::Now() - described;
  snapshot.redacted_frames = pending->tree.redacted_frames;
  std::move(pending->done).Run(std::move(snapshot));
}

// Asks the frames about the nodes of the tree and builds the model of them.
void Describe(std::unique_ptr<Pending> pending) {
  Pending* raw = pending.get();
  const bool selectors =
      raw->request.with_selectors && raw->request.scope != Scope::kText;
  CollectFrameDetails(
      raw->contents.get(), raw->tree, raw->content.document_identifiers,
      /*actionable_only=*/raw->request.scope == Scope::kInteractive &&
          !raw->request.root,
      selectors, base::BindOnce(&OnDetails, std::move(pending)));
}

void OnFound(std::unique_ptr<Pending> pending,
             std::optional<std::vector<std::vector<int32_t>>> ids_by_frame) {
  if (!ids_by_frame) {
    Fail(std::move(pending), SnapshotProblem::kInvalidQuery);
    return;
  }
  if (!pending->contents) {
    Fail(std::move(pending), SnapshotProblem::kNoContent);
    return;
  }
  Keep(*pending,
       FoundNodes(pending->tree, *ids_by_frame, pending->request.max_nodes));
  Describe(std::move(pending));
}

// A text or role query: names and roles need the details of every node (no
// selectors, they cost the most), then only what was found is described.
void OnAllDetails(std::unique_ptr<Pending> pending,
                  std::vector<FrameDetails> details) {
  if (!pending->contents) {
    Fail(std::move(pending), SnapshotProblem::kNoContent);
    return;
  }
  PageContext context;
  context.all_nodes = true;
  context.max_nodes = pending->tree.nodes.size();
  const base::DictValue model = PageModel(pending->tree, details, context);
  Keep(*pending,
       MatchingNodes(pending->tree, *model.FindList("nodes"),
                     *pending->request.query, pending->request.max_nodes));
  Describe(std::move(pending));
}

void Find(std::unique_ptr<Pending> pending) {
  Pending* raw = pending.get();
  const NodeQuery& query = *raw->request.query;
  if (query.RunsInFrames()) {
    FindInFrames(raw->contents.get(), raw->tree,
                 raw->content.document_identifiers,
                 query.kind == NodeQuery::Kind::kXpath, query.value,
                 static_cast<uint32_t>(raw->request.max_nodes),
                 base::BindOnce(&OnFound, std::move(pending)));
    return;
  }
  CollectFrameDetails(raw->contents.get(), raw->tree,
                      raw->content.document_identifiers,
                      /*actionable_only=*/false, /*with_selectors=*/false,
                      base::BindOnce(&OnAllDetails, std::move(pending)));
}

// The nodes a snapshot without a query is about; false when its root is in no
// frame of the page.
bool Narrow(Pending& pending) {
  if (pending.request.root) {
    std::vector<TreeNode> nodes = NodesAt(pending.tree, *pending.request.root,
                                          pending.request.whole_root);
    if (nodes.empty()) {
      return false;
    }
    Keep(pending, std::move(nodes));
  } else if (pending.request.point) {
    KeepTopmost(pending.tree, *pending.request.point,
                DensityOf(*pending.contents));
  } else if (pending.request.scope != Scope::kText) {
    MarkCovered(pending.tree);
  }
  return true;
}

void OnContent(std::unique_ptr<Pending> pending,
               optimization_guide::AIPageContentResultOrError result) {
  if (!result.has_value() || !pending->contents) {
    LOG(ERROR) << "luzarix tracer: no page content"
               << (result.has_value() ? "" : ": " + result.error().message);
    using Status = optimization_guide::AIPageContentExtractionStatus;
    const bool silent = !result.has_value() &&
                        result.error().status == Status::kMainFrameTimeout;
    Fail(std::move(pending),
         silent ? SnapshotProblem::kNoAnswer : SnapshotProblem::kNoContent);
    return;
  }
  pending->extracted = base::TimeTicks::Now();
  pending->content = std::move(*result);
  pending->tree = FlattenPageContent(pending->content.proto,
                                     pending->request.scope == Scope::kText
                                         ? TreeContent::kTextRuns
                                         : TreeContent::kElements);
  if (pending->request.query) {
    Find(std::move(pending));
    return;
  }
  if (!Narrow(*pending)) {
    Fail(std::move(pending), SnapshotProblem::kNoSuchNode);
    return;
  }
  Describe(std::move(pending));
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
