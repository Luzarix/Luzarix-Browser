// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/input/page_drag.h"

#include <utility>

#include "base/run_loop.h"
#include "luzarix/browser/hooks/page_drags.h"
#include "luzarix/browser/input/drag_session.h"
#include "ui/aura/env.h"
#include "ui/aura/window_event_dispatcher.h"
#include "ui/aura/window_tree_host.h"
#include "ui/base/clipboard/file_info.h"
#include "ui/base/dragdrop/drag_drop_types.h"
#include "ui/base/dragdrop/os_exchange_data.h"
#include "ui/events/event_constants.h"
#include "ui/gfx/geometry/rect.h"

namespace luzarix::input {

namespace {

using ui::mojom::DragOperation;

// Chrome tells the page of the end of a drag a little after the drop: the
// place is still the pointer's then.
constexpr base::TimeDelta kEndTold = base::Seconds(2);

// What a file manager allows to be done with its files.
constexpr int kFileOperations = ui::DragDropTypes::DRAG_COPY |
                                ui::DragDropTypes::DRAG_MOVE |
                                ui::DragDropTypes::DRAG_LINK;

}  // namespace

// static
PageDrag& PageDrag::Get() {
  static base::NoDestructor<PageDrag> drag;
  return *drag;
}

PageDrag::PageDrag() {
  hooks::SetPageDragSource({.inside = &Inside, .pointer = &Pointer});
}

PageDrag::~PageDrag() = default;

// static
bool PageDrag::Inside(const aura::Window* root) {
  return Get().replaced_.contains(const_cast<aura::Window*>(root));
}

// static
std::optional<gfx::Point> PageDrag::Pointer() {
  const PageDrag& drag = Get();
  const bool ours = drag.session_ || Inside(drag.root_) ||
                    base::TimeTicks::Now() - drag.ended_ < kEndTold;
  if (!drag.root_ || !ours) {
    return std::nullopt;
  }
  return drag.at_ + drag.root_->GetBoundsInScreen().OffsetFromOrigin();
}

void PageDrag::Press(aura::Window* root, const gfx::Point& at) {
  if (session_) {
    return;
  }
  root_ = root;
  at_ = at;
  Watch(root);
  aura::client::DragDropClient* client = aura::client::GetDragDropClient(root);
  if (client != this) {
    replaced_[root] = client;
    aura::client::SetDragDropClient(root, this);
  }
}

bool PageDrag::Move(aura::Window* root, const gfx::Point& at, int flags) {
  if (root == root_) {
    at_ = at;
  }
  if (!session_ || session_->root() != root) {
    return false;
  }
  session_->Move(at, flags);
  return true;
}

bool PageDrag::Release(aura::Window* root, const gfx::Point& at, int flags) {
  if (!Move(root, at, flags)) {
    Restore(root);
    return false;
  }
  Finish(session_->Drop(flags));
  Restore(root);
  // As after a platform drag, which takes the button's release for itself.
  root->GetHost()->dispatcher()->OnHostLostMouseGrab();
  aura::Env* env = aura::Env::GetInstance();
  env->set_mouse_button_flags(env->mouse_button_flags() &
                              ~ui::EF_LEFT_MOUSE_BUTTON);
  return true;
}

bool PageDrag::Carry(aura::Window* root,
                     const gfx::Point& at,
                     const std::vector<base::FilePath>& files) {
  if (session_) {
    return false;
  }
  std::vector<ui::FileInfo> infos;
  for (const base::FilePath& file : files) {
    infos.emplace_back(file, file.BaseName());
  }
  auto data = std::make_unique<ui::OSExchangeData>();
  data->SetFilenames(infos);
  root_ = root;
  at_ = at;
  Watch(root);
  session_ = std::make_unique<DragSession>(
      std::move(data), root, at, kFileOperations, ui::EF_LEFT_MOUSE_BUTTON);
  return true;
}

bool PageDrag::Escape() {
  if (!session_) {
    return false;
  }
  Finish(DragOperation::kNone);
  return true;
}

// Returns when the drag has ended, as the platform's client does; the
// commands that move and drop it run in the nested loop.
DragOperation PageDrag::StartDragAndDrop(
    std::unique_ptr<ui::OSExchangeData> data,
    aura::Window* root_window,
    aura::Window* source_window,
    const gfx::Point& screen_location,
    int allowed_operations,
    ui::mojom::DragEventSource source) {
  if (session_ || root_window != root_) {
    return DragOperation::kNone;
  }
  Watch(source_window);
  source_ = source_window;
  base::RunLoop loop(base::RunLoop::Type::kNestableTasksAllowed);
  finished_ = loop.QuitClosure();
  session_ = std::make_unique<DragSession>(std::move(data), root_window, at_,
                                           allowed_operations,
                                           ui::EF_LEFT_MOUSE_BUTTON);
  loop.Run();
  return result_;
}

void PageDrag::DragCancel() {
  Escape();
}

bool PageDrag::IsDragDropInProgress() {
  return !!session_;
}

// Nobody observes the platform's client on Windows either.
void PageDrag::AddObserver(aura::client::DragDropClientObserver* observer) {}
void PageDrag::RemoveObserver(aura::client::DragDropClientObserver* observer) {}

void PageDrag::OnWindowDestroying(aura::Window* window) {
  watched_.RemoveObservation(window);
  replaced_.erase(window);
  if (session_ && (window == source_ || window == session_->root())) {
    Finish(DragOperation::kNone);
  }
  if (window == root_) {
    root_ = nullptr;
  }
}

void PageDrag::Finish(DragOperation operation) {
  session_.reset();
  source_ = nullptr;
  result_ = operation;
  ended_ = base::TimeTicks::Now();
  if (finished_) {
    std::move(finished_).Run();
  }
}

void PageDrag::Restore(aura::Window* root) {
  const auto found = replaced_.find(root);
  if (found == replaced_.end()) {
    return;
  }
  if (aura::client::GetDragDropClient(root) == this) {
    aura::client::SetDragDropClient(root, found->second);
  }
  replaced_.erase(found);
}

void PageDrag::Watch(aura::Window* window) {
  if (!watched_.IsObservingSource(window)) {
    watched_.AddObservation(window);
  }
}

}  // namespace luzarix::input
