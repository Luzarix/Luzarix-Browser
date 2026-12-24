// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/hooks/page_cursors.h"

#include <utility>

#include "base/no_destructor.h"

namespace luzarix::hooks {

namespace {

using Watchers = base::RepeatingCallbackList<PageCursorCallback::RunType>;

Watchers& GetWatchers() {
  static base::NoDestructor<Watchers> watchers;
  return *watchers;
}

}  // namespace

base::CallbackListSubscription WatchPageCursors(PageCursorCallback told) {
  return GetWatchers().Add(std::move(told));
}

void PageShowsCursor(const aura::Window* view, ui::mojom::CursorType type) {
  GetWatchers().Notify(view, type);
}

}  // namespace luzarix::hooks
