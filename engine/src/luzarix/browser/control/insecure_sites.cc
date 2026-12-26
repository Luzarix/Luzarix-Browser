// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/control/insecure_sites.h"

#include "chrome/browser/ssl/ask_before_http_dialog_controller.h"
#include "components/tabs/public/tab_interface.h"
#include "content/public/browser/web_contents.h"

namespace luzarix::control {

namespace {

// The dialog open over |page|, null without one.
AskBeforeHttpDialogController* OpenDialog(content::WebContents& page) {
  tabs::TabInterface* tab = tabs::TabInterface::MaybeGetFromContents(&page);
  AskBeforeHttpDialogController* dialog =
      tab ? AskBeforeHttpDialogController::From(tab) : nullptr;
  return dialog && dialog->HasOpenDialog() ? dialog : nullptr;
}

}  // namespace

bool AsksAboutInsecureSite(content::WebContents& page) {
  return OpenDialog(page) != nullptr;
}

bool AnswerInsecureSite(content::WebContents& page, bool accept) {
  AskBeforeHttpDialogController* dialog = OpenDialog(page);
  if (!dialog) {
    return false;
  }
  if (accept) {
    dialog->ProceedForTesting();
  } else {
    dialog->CancelForTesting();
  }
  return true;
}

}  // namespace luzarix::control
