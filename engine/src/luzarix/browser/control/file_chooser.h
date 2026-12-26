// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_CONTROL_FILE_CHOOSER_H_
#define LUZARIX_BROWSER_CONTROL_FILE_CHOOSER_H_

#include <optional>
#include <vector>

#include "base/files/file_path.h"
#include "base/functional/callback.h"
#include "base/memory/scoped_refptr.h"
#include "base/time/time.h"
#include "base/timer/timer.h"
#include "content/public/browser/web_contents_user_data.h"
#include "luzarix/browser/input/unseen_dialog.h"
#include "third_party/blink/public/mojom/choosers/file_chooser.mojom.h"

namespace content {
class FileSelectListener;
class RenderFrameHost;
}  // namespace content

namespace luzarix::control {

// The file dialog of one page, answered over the API (`element.files`). The
// page gets the files the way Chrome's own dialog returns them. In an offscreen
// host no dialog may appear on the user's desktop: there it stays open here,
// unseen, until files come, the page asks again or goes away.
class FileChooser : public content::WebContentsUserData<FileChooser> {
 public:
  using Answered = base::OnceCallback<void(bool answered)>;
  using Mode = blink::mojom::FileChooserParams::Mode;

  FileChooser(const FileChooser&) = delete;
  FileChooser& operator=(const FileChooser&) = delete;
  ~FileChooser() override;

  static FileChooser& Of(content::WebContents& page);

  // Every file dialog of the browser is asked for here first (UI thread).
  static void TakeOver();

  // Gives |files| to the open dialog, or to the next one within |wait|, as a
  // person who needs |choosing| to find them in it.
  void Give(std::vector<base::FilePath> files,
            base::TimeDelta wait,
            base::TimeDelta choosing,
            Answered answered);

 private:
  friend class content::WebContentsUserData<FileChooser>;

  explicit FileChooser(content::WebContents* page);

  // A page asks for files; false leaves it to Chrome's dialog.
  static bool OnAsked(content::RenderFrameHost* frame,
                      content::FileSelectListener* listener,
                      const blink::mojom::FileChooserParams& params);

  // The dialog is open and its files are known.
  void Choose();
  void Return();
  void Cancel();
  void Done(bool answered);

  // The open dialog.
  scoped_refptr<content::FileSelectListener> open_;
  std::optional<input::UnseenDialog> unseen_;
  Mode mode_ = Mode::kOpen;
  // Files for it, or for the next one.
  std::vector<base::FilePath> prepared_;
  base::TimeDelta choosing_;
  Answered answered_;
  // Until a dialog opens, then until its files are chosen.
  base::OneShotTimer wait_;

  WEB_CONTENTS_USER_DATA_KEY_DECL();
};

}  // namespace luzarix::control

#endif  // LUZARIX_BROWSER_CONTROL_FILE_CHOOSER_H_
