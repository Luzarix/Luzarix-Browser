// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/hooks/dialog_events.h"

#include <utility>

#include "base/no_destructor.h"

namespace luzarix::hooks {

namespace {

DialogSink& Sink() {
  static base::NoDestructor<DialogSink> sink;
  return *sink;
}

// content::JavaScriptDialogType: ALERT, CONFIRM, PROMPT.
std::string_view KindOf(int dialog_type) {
  switch (dialog_type) {
    case 1:
      return "confirm";
    case 2:
      return "prompt";
    default:
      return "alert";
  }
}

}  // namespace

void SetDialogSink(DialogSink sink) {
  Sink() = std::move(sink);
}

void NotifyDialogOpened(content::WebContents* contents,
                        int dialog_type,
                        const std::u16string& message,
                        const std::u16string& default_text) {
  if (Sink()) {
    Sink().Run(contents, {.kind = KindOf(dialog_type),
                          .message = message,
                          .default_text = default_text});
  }
}

void NotifyBeforeUnloadDialog(content::WebContents* contents) {
  if (Sink()) {
    Sink().Run(contents, {.kind = "beforeunload"});
  }
}

void NotifyLoginDialog(content::WebContents* contents,
                       const std::u16string& authority,
                       const std::u16string& explanation,
                       const std::string& origin) {
  if (Sink() && contents) {
    const std::u16string message =
        explanation.empty() ? authority : authority + u"\n" + explanation;
    Sink().Run(contents,
               {.kind = "login", .message = message, .origin = origin});
  }
}

void NotifyInsecureSite(content::WebContents* contents,
                        const std::u16string& message,
                        const std::string& origin) {
  if (Sink()) {
    Sink().Run(contents, {.kind = "insecure_site",
                          .message = message,
                          .origin = origin});
  }
}

}  // namespace luzarix::hooks
