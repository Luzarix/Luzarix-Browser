// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_TRACER_SNAPSHOT_H_
#define LUZARIX_BROWSER_TRACER_SNAPSHOT_H_

#include <cstdint>
#include <optional>

#include "base/functional/callback.h"
#include "base/time/time.h"
#include "base/values.h"

namespace content {
class WebContents;
}

namespace luzarix::tracer {

enum class Scope { kInteractive, kFull };

struct SnapshotRequest {
  Scope scope = Scope::kInteractive;
  bool with_selectors = true;
  uint64_t revision = 0;
};

struct Snapshot {
  // The lbt/1 page model.
  base::DictValue model;
  // Chromium's page content extraction (every frame), the frames' helpers
  // (details, selectors), building the model.
  base::TimeDelta extraction;
  base::TimeDelta details;
  base::TimeDelta build;
  int redacted_frames = 0;
};

using SnapshotCallback = base::OnceCallback<void(std::optional<Snapshot>)>;

// The page model of |contents|' primary page: Chromium's Annotated Page
// Content of every frame (cross-origin ones included) and the tracer helpers'
// details, built in the browser process. Nothing runs in the page's worlds.
// nullopt when the page could not be read.
void TakeSnapshot(content::WebContents* contents,
                  const SnapshotRequest& request,
                  SnapshotCallback done);

}  // namespace luzarix::tracer

#endif  // LUZARIX_BROWSER_TRACER_SNAPSHOT_H_
