// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_CONTROL_UNSEEN_FILE_DIALOG_H_
#define LUZARIX_BROWSER_CONTROL_UNSEEN_FILE_DIALOG_H_

namespace luzarix::control {

// From now on every file dialog Chrome opens by itself (the File System Access
// API, "Save as", an upload of a folder) is one nobody sees: the page loses the
// focus as under a real one, and gets it back with "cancelled" after the time a
// person takes to close it. For an offscreen host; once, UI thread.
void ReplaceFileDialogs();

}  // namespace luzarix::control

#endif  // LUZARIX_BROWSER_CONTROL_UNSEEN_FILE_DIALOG_H_
