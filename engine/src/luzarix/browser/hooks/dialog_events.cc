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
    Sink().Run(contents, KindOf(dialog_type), message, default_text);
  }
}

void NotifyBeforeUnloadDialog(content::WebContents* contents) {
  if (Sink()) {
    Sink().Run(contents, "beforeunload", std::u16string(), std::u16string());
  }
}

}  // namespace luzarix::hooks
