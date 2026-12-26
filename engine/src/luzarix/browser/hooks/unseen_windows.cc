// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/hooks/unseen_windows.h"

#include <utility>

#include "base/no_destructor.h"
#include "luzarix/browser/window/window_mode.h"
#include "luzarix/core/chrome/windows_programs.h"

namespace luzarix::hooks {

namespace {

UnseenWindowOpener& Opener() {
  static base::NoDestructor<UnseenWindowOpener> opener;
  return *opener;
}

}  // namespace

void SetUnseenWindowOpener(UnseenWindowOpener opener) {
  Opener() = std::move(opener);
}

void OpenUnseen(content::WebContents* page, base::OnceClosure closed) {
  if (Opener()) {
    Opener().Run(page, std::move(closed));
  } else {
    std::move(closed).Run();
  }
}

void CloseUnseen(base::OnceClosure close) {
  // Nothing covers a page of its own here: Chrome's window does.
  OpenUnseen(nullptr, std::move(close));
}

bool MayTellProgram(std::string_view scheme) {
  return !window::IsOffscreen() || core::IsProgramOfWindows(scheme);
}

}  // namespace luzarix::hooks
