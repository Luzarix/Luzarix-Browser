// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_CONTROL_UNSEEN_WINDOWS_H_
#define LUZARIX_BROWSER_CONTROL_UNSEEN_WINDOWS_H_

namespace luzarix::control {

// From now on every window that would open over a page of this offscreen host
// is one nobody sees, closed after the time a person takes: file dialogs
// (ReplaceFileDialogs) and those of luzarix/browser/hooks/unseen_windows.h.
// Once, UI thread.
void KeepWindowsUnseen();

}  // namespace luzarix::control

#endif  // LUZARIX_BROWSER_CONTROL_UNSEEN_WINDOWS_H_
