// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/input/drag_session.h"

#include <utility>

#include "base/location.h"
#include "base/time/time.h"
#include "ui/aura/client/drag_drop_delegate.h"
#include "ui/base/dragdrop/drag_drop_types.h"
#include "ui/base/dragdrop/drop_target_event.h"
#include "ui/base/dragdrop/os_exchange_data.h"
#include "ui/compositor/layer_tree_owner.h"
#include "ui/gfx/geometry/point_f.h"

namespace luzarix::input {

namespace {

// How often Windows repeats where a resting pointer is.
constexpr base::TimeDelta kRestingInterval = base::Milliseconds(50);

aura::client::DragDropDelegate* DelegateOf(aura::Window* window) {
  return window ? aura::client::GetDragDropDelegate(window) : nullptr;
}

}  // namespace

DragSession::DragSession(std::unique_ptr<ui::OSExchangeData> data,
                         aura::Window* root,
                         const gfx::Point& at,
                         int operations,
                         int flags)
    : data_(std::move(data)),
      root_(*root),
      operations_(operations),
      at_(at),
      flags_(flags) {
  resting_.Start(FROM_HERE, kRestingInterval, this, &DragSession::Tell);
  Tell();
}

DragSession::~DragSession() {
  Leave();
}

void DragSession::Move(const gfx::Point& at, int flags) {
  at_ = at;
  flags_ = flags;
  Tell();
}

ui::mojom::DragOperation DragSession::Drop(int flags) {
  flags_ = flags;
  aura::client::DragDropDelegate* delegate = DelegateOf(target_);
  ui::mojom::DragOperation done = ui::mojom::DragOperation::kNone;
  if (!delegate || accepted_ == ui::DragDropTypes::DRAG_NONE) {
    return done;
  }
  resting_.Stop();
  aura::client::DragDropDelegate::DropCallback drop =
      delegate->GetDropCallback(Event());
  watched_.Reset();
  target_ = nullptr;
  if (drop) {
    std::move(drop).Run(std::move(data_), done,
                        /*drag_image_layer_owner=*/nullptr);
  }
  return done;
}

void DragSession::OnWindowDestroying(aura::Window* window) {
  watched_.Reset();
  target_ = nullptr;
}

void DragSession::Tell() {
  aura::Window* over = root_->GetEventHandlerForPoint(at_);
  if (!DelegateOf(over)) {
    over = nullptr;
  }
  if (over != target_) {
    Leave();
    Enter(over);
  }
  accepted_ = over ? DelegateOf(over)->OnDragUpdated(Event()).drag_operation
                   : ui::DragDropTypes::DRAG_NONE;
}

void DragSession::Enter(aura::Window* window) {
  if (window) {
    target_ = window;
    watched_.Observe(window);
    DelegateOf(window)->OnDragEntered(Event());
  }
}

void DragSession::Leave() {
  if (aura::client::DragDropDelegate* delegate = DelegateOf(target_)) {
    delegate->OnDragExited();
  }
  watched_.Reset();
  target_ = nullptr;
}

ui::DropTargetEvent DragSession::Event() const {
  const gfx::PointF at(at_);
  gfx::PointF inside = at;
  aura::Window::ConvertPointToTarget(root(), target_, &inside);
  ui::DropTargetEvent event(*data_, inside, at, operations_);
  event.SetFlags(flags_);
  return event;
}

}  // namespace luzarix::input
