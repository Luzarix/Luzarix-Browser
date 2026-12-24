// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_INPUT_DRAG_SESSION_H_
#define LUZARIX_BROWSER_INPUT_DRAG_SESSION_H_

#include <memory>

#include "base/memory/raw_ptr.h"
#include "base/memory/raw_ref.h"
#include "base/scoped_observation.h"
#include "base/timer/timer.h"
#include "ui/aura/window.h"
#include "ui/aura/window_observer.h"
#include "ui/base/dragdrop/mojom/drag_drop_types.mojom.h"
#include "ui/gfx/geometry/point.h"

namespace ui {
class DropTargetEvent;
class OSExchangeData;
}  // namespace ui

namespace luzarix::input {

// Data dragged over a window: tells the parts of the window the pointer
// enters, crosses and leaves, as the platform tells them of its drags (again
// and again, also while the pointer rests), and drops it.
class DragSession : public aura::WindowObserver {
 public:
  // |operations|: what the source allows (ui::DragDropTypes::DRAG_*). |root|
  // outlives the session.
  DragSession(std::unique_ptr<ui::OSExchangeData> data,
              aura::Window* root,
              const gfx::Point& at,
              int operations,
              int flags);
  DragSession(const DragSession&) = delete;
  DragSession& operator=(const DragSession&) = delete;
  // Leaves the window unless Drop() was called.
  ~DragSession() override;

  aura::Window* root() const { return &*root_; }

  // |at| in DIPs of the window, |flags| the ui::EF_* held.
  void Move(const gfx::Point& at, int flags);
  // Drops the data where the pointer is; returns what was done with it.
  ui::mojom::DragOperation Drop(int flags);

 private:
  // aura::WindowObserver:
  void OnWindowDestroying(aura::Window* window) override;

  void Tell();
  void Enter(aura::Window* window);
  void Leave();
  ui::DropTargetEvent Event() const;

  std::unique_ptr<ui::OSExchangeData> data_;
  const raw_ref<aura::Window> root_;
  const int operations_;
  gfx::Point at_;
  int flags_;
  // What the target would do with the data.
  int accepted_ = 0;
  raw_ptr<aura::Window> target_ = nullptr;
  base::ScopedObservation<aura::Window, aura::WindowObserver> watched_{this};
  base::RepeatingTimer resting_;
};

}  // namespace luzarix::input

#endif  // LUZARIX_BROWSER_INPUT_DRAG_SESSION_H_
