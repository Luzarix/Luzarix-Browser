// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_HOOKS_DIALOG_EVENTS_H_
#define LUZARIX_BROWSER_HOOKS_DIALOG_EVENTS_H_

#include <string>
#include <string_view>

#include "base/functional/callback.h"

namespace content {
class WebContents;
}

namespace luzarix::hooks {

// Who hears that a page opened a JavaScript dialog (lbc/1 `dialog.opened`):
// the page, the kind (`alert`, `confirm`, `prompt`, `beforeunload`), the
// message and a prompt's default text. Set by the control endpoint; the UI
// thread only.
using DialogSink =
    base::RepeatingCallback<void(content::WebContents* contents,
                                 std::string_view kind,
                                 const std::u16string& message,
                                 const std::u16string& default_text)>;

void SetDialogSink(DialogSink sink);

// Chrome's tab-modal dialog manager shows (or holds, for a background tab) a
// dialog of |dialog_type| (content::JavaScriptDialogType as an int).
void NotifyDialogOpened(content::WebContents* contents,
                        int dialog_type,
                        const std::u16string& message,
                        const std::u16string& default_text);

// The same for a beforeunload dialog.
void NotifyBeforeUnloadDialog(content::WebContents* contents);

}  // namespace luzarix::hooks

#endif  // LUZARIX_BROWSER_HOOKS_DIALOG_EVENTS_H_
