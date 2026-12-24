// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_HOOKS_FILE_DIALOGS_H_
#define LUZARIX_BROWSER_HOOKS_FILE_DIALOGS_H_

#include "base/functional/callback.h"
#include "third_party/blink/public/mojom/choosers/file_chooser.mojom-forward.h"

namespace content {
class FileSelectListener;
class RenderFrameHost;
}  // namespace content

namespace luzarix::hooks {

// Who is asked before Chrome opens a file dialog for a page: true when it
// answers |listener| itself, now or later. Set by the control endpoint; the UI
// thread only.
using FileDialogTaker =
    base::RepeatingCallback<bool(content::RenderFrameHost* frame,
                                 content::FileSelectListener* listener,
                                 const blink::mojom::FileChooserParams&)>;

void SetFileDialogTaker(FileDialogTaker taker);

// Chrome's FileSelectHelper calls it first: false goes on to the dialog.
bool TakeFileDialog(content::RenderFrameHost* frame,
                    content::FileSelectListener* listener,
                    const blink::mojom::FileChooserParams& params);

}  // namespace luzarix::hooks

#endif  // LUZARIX_BROWSER_HOOKS_FILE_DIALOGS_H_
