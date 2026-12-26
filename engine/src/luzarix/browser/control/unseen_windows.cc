// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/control/unseen_windows.h"

#include <memory>
#include <utility>

#include "base/functional/bind.h"
#include "base/functional/callback.h"
#include "base/location.h"
#include "base/task/single_thread_task_runner.h"
#include "content/public/browser/web_contents.h"
#include "luzarix/browser/control/unseen_file_dialog.h"
#include "luzarix/browser/hooks/unseen_windows.h"
#include "luzarix/browser/input/unseen_dialog.h"

namespace luzarix::control {

namespace {

void Close(std::unique_ptr<input::UnseenDialog> dialog,
           base::OnceClosure closed) {
  dialog.reset();
  std::move(closed).Run();
}

void Open(content::WebContents* page, base::OnceClosure closed) {
  auto dialog = std::make_unique<input::UnseenDialog>(
      page ? page->GetTopLevelNativeWindow() : gfx::NativeWindow());
  base::SingleThreadTaskRunner::GetCurrentDefault()->PostDelayedTask(
      FROM_HERE,
      base::BindOnce(&Close, std::move(dialog), std::move(closed)),
      input::UnseenDialog::TimeToClose());
}

}  // namespace

void KeepWindowsUnseen() {
  ReplaceFileDialogs();
  hooks::SetUnseenWindowOpener(base::BindRepeating(&Open));
}

}  // namespace luzarix::control
