// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_INPUT_PAGE_DRAG_H_
#define LUZARIX_BROWSER_INPUT_PAGE_DRAG_H_

#include <map>
#include <memory>
#include <optional>
#include <vector>

#include "base/files/file_path.h"
#include "base/functional/callback.h"
#include "base/memory/raw_ptr.h"
#include "base/no_destructor.h"
#include "base/scoped_multi_source_observation.h"
#include "base/time/time.h"
#include "ui/aura/client/drag_drop_client.h"
#include "ui/aura/window.h"
#include "ui/aura/window_observer.h"
#include "ui/base/dragdrop/mojom/drag_drop_types.mojom.h"
#include "ui/gfx/geometry/point.h"

namespace luzarix::input {

class DragSession;

// Drags of the API's pointer. While its left button (or a finger) is down in a
// window, this is the window's drag-and-drop client in place of the platform's:
// what a page starts to drag goes through the same Chrome code as a platform
// drag, but follows the API's pointer and never leaves the engine. One drag at
// a time in the whole browser, as on a platform.
class PageDrag : public aura::client::DragDropClient,
                 public aura::WindowObserver {
 public:
  static PageDrag& Get();

  PageDrag(const PageDrag&) = delete;
  PageDrag& operator=(const PageDrag&) = delete;

  // The pointer went down at |at| in |root| (DIPs of the window).
  void Press(aura::Window* root, const gfx::Point& at);
  // Moves the drag in |root|; false when there is none and the page gets the
  // event. |flags|: the ui::EF_* held.
  bool Move(aura::Window* root, const gfx::Point& at, int flags);
  // Drops what is dragged in |root|; false when there is none and the page
  // gets the event.
  bool Release(aura::Window* root, const gfx::Point& at, int flags);
  // Brings |files| into |root| at |at| as from the desktop, until Release();
  // false while another drag lasts.
  bool Carry(aura::Window* root,
             const gfx::Point& at,
             const std::vector<base::FilePath>& files);
  // Ends the drag without a drop; false when there is none.
  bool Escape();

 private:
  friend class base::NoDestructor<PageDrag>;

  PageDrag();
  ~PageDrag() override;

  static bool Inside(const aura::Window* root);
  static std::optional<gfx::Point> Pointer();

  // aura::client::DragDropClient:
  ui::mojom::DragOperation StartDragAndDrop(
      std::unique_ptr<ui::OSExchangeData> data,
      aura::Window* root_window,
      aura::Window* source_window,
      const gfx::Point& screen_location,
      int allowed_operations,
      ui::mojom::DragEventSource source) override;
  void DragCancel() override;
  bool IsDragDropInProgress() override;
  void AddObserver(aura::client::DragDropClientObserver* observer) override;
  void RemoveObserver(aura::client::DragDropClientObserver* observer) override;

  // aura::WindowObserver:
  void OnWindowDestroying(aura::Window* window) override;

  void Finish(ui::mojom::DragOperation operation);
  void Restore(aura::Window* root);
  void Watch(aura::Window* window);

  // The platform's clients of the windows the pointer is down in.
  std::map<aura::Window*,
           raw_ptr<aura::client::DragDropClient, DisableDanglingPtrDetection>>
      replaced_;
  base::ScopedMultiSourceObservation<aura::Window, aura::WindowObserver>
      watched_{this};

  // The window and the place of the last press or drag.
  raw_ptr<aura::Window> root_ = nullptr;
  gfx::Point at_;

  std::unique_ptr<DragSession> session_;
  // The window of the page that started it; null for files.
  raw_ptr<aura::Window> source_ = nullptr;
  // Ends the loop StartDragAndDrop() waits in.
  base::OnceClosure finished_;
  ui::mojom::DragOperation result_ = ui::mojom::DragOperation::kNone;
  base::TimeTicks ended_;
};

}  // namespace luzarix::input

#endif  // LUZARIX_BROWSER_INPUT_PAGE_DRAG_H_
