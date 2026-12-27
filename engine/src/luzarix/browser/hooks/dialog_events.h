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

// A dialog a page waits for: `alert`, `confirm`, `prompt`, `beforeunload`,
// `login` (a server asks for a name and a password) or `insecure_site` (Chrome
// asks before it loads a site without HTTPS).
struct PageDialog {
  std::string_view kind;
  std::u16string message;
  // Of a prompt.
  std::u16string default_text;
  // Who asks for a login; the site without HTTPS.
  std::string origin;
};

// Who hears that a page opened a dialog (lbc/1 `dialog.opened`). Set by the
// control endpoint; the UI thread only.
using DialogSink = base::RepeatingCallback<void(content::WebContents* contents,
                                                const PageDialog& dialog)>;

void SetDialogSink(DialogSink sink);

// Chrome's tab-modal dialog manager shows (or holds, for a background tab) a
// dialog of |dialog_type| (content::JavaScriptDialogType as an int).
void NotifyDialogOpened(content::WebContents* contents,
                        int dialog_type,
                        const std::u16string& message,
                        const std::u16string& default_text);

// The same for a beforeunload dialog.
void NotifyBeforeUnloadDialog(content::WebContents* contents);

// Chrome shows its login dialog, which says |authority| and |explanation|.
void NotifyLoginDialog(content::WebContents* contents,
                       const std::u16string& authority,
                       const std::u16string& explanation,
                       const std::string& origin);

// Chrome asks over a blank page, saying |message|, whether to go on to
// |origin|, which has no secure connection.
void NotifyInsecureSite(content::WebContents* contents,
                        const std::u16string& message,
                        const std::string& origin);

}  // namespace luzarix::hooks

#endif  // LUZARIX_BROWSER_HOOKS_DIALOG_EVENTS_H_
