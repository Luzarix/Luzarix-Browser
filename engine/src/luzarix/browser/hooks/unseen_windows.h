// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_HOOKS_UNSEEN_WINDOWS_H_
#define LUZARIX_BROWSER_HOOKS_UNSEEN_WINDOWS_H_

#include <string_view>

#include "base/functional/callback.h"

namespace content {
class WebContents;
}

// The windows a page can make Chrome or Windows open over it (a question, a
// share sheet, a passkey). In an offscreen host nobody sees them, and nothing
// may appear on the desktop of the computer: the callers ask
// luzarix::window::IsOffscreen() first. UI thread.
namespace luzarix::hooks {

// Opens an unseen window over a page and runs the closure when it closes.
using UnseenWindowOpener =
    base::RepeatingCallback<void(content::WebContents*, base::OnceClosure)>;

void SetUnseenWindowOpener(UnseenWindowOpener opener);

// In place of a real window over |page|: the page is not in the active window
// until a person would have closed it; |closed| runs then.
void OpenUnseen(content::WebContents* page, base::OnceClosure closed);

// For a window Chrome opened by itself, unseen: |close|, which cancels it, runs
// when a person would have closed it.
void CloseUnseen(base::OnceClosure close);

// Whether a page may learn that links of |scheme| open a program here. Any
// program in a host with seen windows: a person is asked there. In an offscreen
// one only what every Windows has: the programs the owner of the computer
// installed are the same in all profiles.
bool MayTellProgram(std::string_view scheme);

}  // namespace luzarix::hooks

#endif  // LUZARIX_BROWSER_HOOKS_UNSEEN_WINDOWS_H_
