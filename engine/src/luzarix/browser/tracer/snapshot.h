// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_TRACER_SNAPSHOT_H_
#define LUZARIX_BROWSER_TRACER_SNAPSHOT_H_

#include <cstdint>
#include <optional>
#include <string>

#include "base/functional/callback.h"
#include "base/time/time.h"
#include "base/types/expected.h"
#include "base/values.h"
#include "luzarix/browser/tracer/node_choice.h"
#include "luzarix/browser/tracer/node_query.h"
#include "ui/gfx/geometry/point_f.h"

namespace content {
class WebContents;
}

namespace luzarix::tracer {

// kText: the runs of readable text, each with its whole text.
enum class Scope { kInteractive, kFull, kText };

// The most nodes a caller may ask for; what it gets without asking.
inline constexpr size_t kDefaultMaxNodes = 100000;

struct SnapshotRequest {
  Scope scope = Scope::kInteractive;
  bool with_selectors = true;
  uint64_t revision = 0;
  // The model is cut (and says so) after this many nodes.
  size_t max_nodes = kDefaultMaxNodes;
  // Only the nodes this finds, with the scope kFull.
  std::optional<NodeQuery> query;
  // Only this node and, |whole_root|, what is in it.
  std::optional<NodeId> root;
  bool whole_root = true;
  // Only the topmost node at this point of the viewport (CSS pixels), with
  // the scope kFull.
  std::optional<gfx::PointF> point;
};

struct Snapshot {
  // The lbt/1 page model.
  base::DictValue model;
  // Of the model's first node, when a query or a root asked for it.
  NodeAction action;
  // Chromium's page content extraction (every frame), the frames' helpers
  // (details, selectors), building the model.
  base::TimeDelta extraction;
  base::TimeDelta details;
  base::TimeDelta build;
  int redacted_frames = 0;
};

enum class SnapshotProblem {
  // The page went away or its content could not be read.
  kNoContent,
  // The query's selector or expression does not parse.
  kInvalidQuery,
  // The root is not in the page.
  kNoSuchNode,
  // The page is there and does not answer: its scripts keep it busy, or it is
  // just being replaced.
  kNoAnswer,
};

using SnapshotCallback =
    base::OnceCallback<void(base::expected<Snapshot, SnapshotProblem>)>;

// The page model of |contents|' primary page: Chromium's Annotated Page
// Content of every frame (cross-origin ones included) and the tracer helpers'
// details, built in the browser process. Nothing runs in the page's worlds.
// |done| always runs.
void TakeSnapshot(content::WebContents* contents,
                  const SnapshotRequest& request,
                  SnapshotCallback done);

}  // namespace luzarix::tracer

#endif  // LUZARIX_BROWSER_TRACER_SNAPSHOT_H_
