// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/control/unseen_file_dialog.h"

#include <memory>
#include <optional>
#include <string>
#include <utility>

#include "base/files/file_path.h"
#include "base/functional/bind.h"
#include "base/rand_util.h"
#include "base/time/time.h"
#include "base/timer/timer.h"
#include "luzarix/browser/input/unseen_dialog.h"
#include "ui/gfx/native_ui_types.h"
#include "ui/shell_dialogs/select_file_dialog.h"
#include "ui/shell_dialogs/select_file_dialog_factory.h"
#include "ui/shell_dialogs/select_file_policy.h"

namespace luzarix::control {

namespace {

// How long a person looks at a dialog before closing it.
constexpr base::TimeDelta kShortestLook = base::Milliseconds(1400);
constexpr base::TimeDelta kLongestLook = base::Milliseconds(4200);

class UnseenFileDialog : public ui::SelectFileDialog {
 public:
  UnseenFileDialog(Listener* listener,
                   std::unique_ptr<ui::SelectFilePolicy> policy)
      : ui::SelectFileDialog(listener, std::move(policy)) {}

 protected:
  ~UnseenFileDialog() override = default;

  bool IsRunning(gfx::NativeWindow owning_window) const override {
    return dialog_.has_value();
  }

  void ListenerDestroyed() override {
    listener_ = nullptr;
    Close();
  }

  void SelectFileImpl(Type type,
                      const std::u16string& title,
                      const base::FilePath& default_path,
                      const FileTypeInfo* file_types,
                      int file_type_index,
                      const base::FilePath::StringType& default_extension,
                      gfx::NativeWindow owning_window,
                      const GURL* caller) override {
    dialog_.emplace(owning_window);
    look_.Start(FROM_HERE, base::RandTimeDelta(kShortestLook, kLongestLook),
                base::BindOnce(&UnseenFileDialog::Cancel, this));
  }

 private:
  bool HasMultipleFileTypeChoicesImpl() override { return false; }

  void Close() {
    dialog_.reset();
    look_.Stop();  // May hold the last reference to this dialog.
  }

  void Cancel() {
    Close();
    if (listener_) {
      listener_->FileSelectionCanceled();
    }
  }

  std::optional<input::UnseenDialog> dialog_;
  base::OneShotTimer look_;
};

class Factory : public ui::SelectFileDialogFactory {
 public:
  ui::SelectFileDialog* Create(
      ui::SelectFileDialog::Listener* listener,
      std::unique_ptr<ui::SelectFilePolicy> policy) override {
    return new UnseenFileDialog(listener, std::move(policy));
  }
};

}  // namespace

void ReplaceFileDialogs() {
  ui::SelectFileDialog::SetFactory(std::make_unique<Factory>());
}

}  // namespace luzarix::control
