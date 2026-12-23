// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/control/file_chooser.h"

#include <string>
#include <utility>

#include "base/functional/bind.h"
#include "components/headless/select_file_dialog/headless_select_file_dialog.h"
#include "content/public/browser/file_select_listener.h"
#include "content/public/browser/render_frame_host.h"
#include "content/public/browser/web_contents.h"
#include "luzarix/browser/hooks/file_dialogs.h"
#include "luzarix/browser/window/window_mode.h"

namespace luzarix::control {

FileChooser::FileChooser(content::WebContents* page)
    : content::WebContentsUserData<FileChooser>(*page) {}

FileChooser::~FileChooser() {
  Cancel();
  Done(false);
}

// static
FileChooser& FileChooser::Of(content::WebContents& page) {
  return *GetOrCreateForWebContents(&page);
}

// static
void FileChooser::TakeOver() {
  hooks::SetFileDialogTaker(base::BindRepeating(&FileChooser::OnAsked));
  // What does not come from an <input> (the File System Access API, "Save as")
  // is cancelled there.
  if (window::IsOffscreen()) {
    headless::HeadlessSelectFileDialogFactory::SetUp();
  }
}

// static
bool FileChooser::OnAsked(content::RenderFrameHost* frame,
                          content::FileSelectListener* listener,
                          const blink::mojom::FileChooserParams& params) {
  content::WebContents* page = content::WebContents::FromRenderFrameHost(frame);
  // A folder's files are found by Chrome's own code only.
  if (!page || params.mode == Mode::kUploadFolder) {
    return false;
  }
  FileChooser& chooser = Of(*page);
  const bool prepared = !chooser.prepared_.empty();
  if (!prepared && !window::IsOffscreen()) {
    return false;
  }
  chooser.Cancel();
  if (prepared) {
    chooser.Return(*listener, std::exchange(chooser.prepared_, {}),
                   params.mode);
    chooser.Done(true);
    return true;
  }
  chooser.open_ = base::WrapRefCounted(listener);
  chooser.mode_ = params.mode;
  return true;
}

void FileChooser::Give(std::vector<base::FilePath> files,
                       base::TimeDelta wait,
                       Answered answered) {
  Done(false);
  answered_ = std::move(answered);
  if (open_) {
    Return(*std::exchange(open_, nullptr), std::move(files), mode_);
    Done(true);
    return;
  }
  if (!wait.is_positive()) {
    Done(false);
    return;
  }
  prepared_ = std::move(files);
  wait_.Start(FROM_HERE, wait,
              base::BindOnce(&FileChooser::Done, base::Unretained(this),
                             /*answered=*/false));
}

void FileChooser::Return(content::FileSelectListener& listener,
                         std::vector<base::FilePath> files,
                         Mode mode) {
  // One file for an input without `multiple`, as its dialog lets choose.
  if (mode != Mode::kOpenMultiple && files.size() > 1) {
    files.resize(1);
  }
  std::vector<blink::mojom::FileChooserFileInfoPtr> chosen;
  for (const base::FilePath& file : files) {
    chosen.push_back(blink::mojom::FileChooserFileInfo::NewNativeFile(
        blink::mojom::NativeFileInfo::New(file, file.BaseName().AsUTF16Unsafe(),
                                          std::vector<std::u16string>())));
  }
  listener.FileSelected(std::move(chosen), base::FilePath(), mode);
}

void FileChooser::Cancel() {
  if (scoped_refptr<content::FileSelectListener> open =
          std::exchange(open_, nullptr)) {
    open->FileSelectionCanceled();
  }
}

void FileChooser::Done(bool answered) {
  wait_.Stop();
  prepared_.clear();
  if (answered_) {
    std::move(answered_).Run(answered);
  }
}

WEB_CONTENTS_USER_DATA_KEY_IMPL(FileChooser);

}  // namespace luzarix::control
