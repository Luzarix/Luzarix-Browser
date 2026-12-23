// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_HOOKS_PAGE_CURSORS_H_
#define LUZARIX_BROWSER_HOOKS_PAGE_CURSORS_H_

#include "base/callback_list.h"
#include "base/functional/callback.h"
#include "ui/base/cursor/mojom/cursor_type.mojom-shared.h"

namespace aura {
class Window;
}

namespace luzarix::hooks {

// The cursor a page shows in the window |view| of its view. UI thread only.
using PageCursorCallback =
    base::RepeatingCallback<void(const aura::Window* view,
                                 ui::mojom::CursorType type)>;

// |told| is called until the subscription goes.
base::CallbackListSubscription WatchPageCursors(PageCursorCallback told);

// Content tells each cursor of a page, also one like the last.
void PageShowsCursor(const aura::Window* view, ui::mojom::CursorType type);

}  // namespace luzarix::hooks

#endif  // LUZARIX_BROWSER_HOOKS_PAGE_CURSORS_H_
