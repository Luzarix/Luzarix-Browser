// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/control/file_chooser.h"

#include <string>
#include <utility>

#include "base/functional/bind.h"
#include "content/public/browser/file_select_listener.h"
#include "content/public/browser/render_frame_host.h"
#include "content/public/browser/web_contents.h"
#include "luzarix/browser/control/unseen_file_dialog.h"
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
  // What does not come from an <input> is cancelled there.
  if (window::IsOffscreen()) {
    ReplaceFileDialogs();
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
  chooser.open_ = base::WrapRefCounted(listener);
  chooser.unseen_.emplace(page->GetTopLevelNativeWindow());
  chooser.mode_ = params.mode;
  if (prepared) {
    chooser.Choose();
  }
  return true;
}

void FileChooser::Give(std::vector<base::FilePath> files,
                       base::TimeDelta wait,
                       base::TimeDelta choosing,
                       Answered answered) {
  Done(false);
  prepared_ = std::move(files);
  choosing_ = choosing;
  answered_ = std::move(answered);
  if (open_) {
    Choose();
    return;
  }
  if (!wait.is_positive()) {
    Done(false);
    return;
  }
  wait_.Start(FROM_HERE, wait,
              base::BindOnce(&FileChooser::Done, base::Unretained(this),
                             /*answered=*/false));
}

void FileChooser::Choose() {
  wait_.Start(FROM_HERE, choosing_,
              base::BindOnce(&FileChooser::Return, base::Unretained(this)));
}

void FileChooser::Return() {
  const scoped_refptr<content::FileSelectListener> open =
      std::exchange(open_, nullptr);
  unseen_.reset();
  std::vector<base::FilePath> files = std::exchange(prepared_, {});
  // One file for an input without `multiple`, as its dialog lets choose.
  if (mode_ != Mode::kOpenMultiple && files.size() > 1) {
    files.resize(1);
  }
  std::vector<blink::mojom::FileChooserFileInfoPtr> chosen;
  for (const base::FilePath& file : files) {
    chosen.push_back(blink::mojom::FileChooserFileInfo::NewNativeFile(
        blink::mojom::NativeFileInfo::New(file, file.BaseName().AsUTF16Unsafe(),
                                          std::vector<std::u16string>())));
  }
  open->FileSelected(std::move(chosen), base::FilePath(), mode_);
  Done(true);
}

void FileChooser::Cancel() {
  if (scoped_refptr<content::FileSelectListener> open =
          std::exchange(open_, nullptr)) {
    unseen_.reset();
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
