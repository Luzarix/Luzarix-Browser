// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_INPUT_UNSEEN_DIALOG_H_
#define LUZARIX_BROWSER_INPUT_UNSEEN_DIALOG_H_

#include "base/memory/weak_ptr.h"
#include "base/time/time.h"
#include "ui/gfx/native_ui_types.h"

namespace views {
class Widget;
}

namespace luzarix::input {

// A dialog of the system over a browser window, in an offscreen host, where
// none may appear. As under a shown one, the page below hears that its window
// is not the active one any more, and that it is again when the dialog closes.
// Another window of the profile is the active one meanwhile, if there is one.
// Nothing for a shown window: its dialogs are real.
class UnseenDialog {
 public:
  // Opens it over the window that holds |owner|, which may be null.
  explicit UnseenDialog(gfx::NativeWindow owner);
  UnseenDialog(const UnseenDialog&) = delete;
  UnseenDialog& operator=(const UnseenDialog&) = delete;
  // Closes it.
  ~UnseenDialog();

  // How long a person looks at a dialog before closing it: another time for
  // each.
  static base::TimeDelta TimeToClose();

 private:
  // The window that was active; null when it was not.
  base::WeakPtr<views::Widget> under_;
};

}  // namespace luzarix::input

#endif  // LUZARIX_BROWSER_INPUT_UNSEEN_DIALOG_H_
