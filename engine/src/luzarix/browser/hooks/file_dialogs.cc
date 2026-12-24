// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/hooks/file_dialogs.h"

#include <utility>

#include "base/no_destructor.h"

namespace luzarix::hooks {

namespace {

FileDialogTaker& Taker() {
  static base::NoDestructor<FileDialogTaker> taker;
  return *taker;
}

}  // namespace

void SetFileDialogTaker(FileDialogTaker taker) {
  Taker() = std::move(taker);
}

bool TakeFileDialog(content::RenderFrameHost* frame,
                    content::FileSelectListener* listener,
                    const blink::mojom::FileChooserParams& params) {
  return Taker() && Taker().Run(frame, listener, params);
}

}  // namespace luzarix::hooks
