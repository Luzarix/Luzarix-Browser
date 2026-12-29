// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_CORE_WINDOW_OWNERSHIP_H_
#define LUZARIX_CORE_WINDOW_OWNERSHIP_H_

#include "luzarix/core/window/activation.h"

namespace luzarix::core::window {

// Whose a window is: a menu, a list and a bubble belong to the window they
// open over, and all of them to one desktop.
class Ownership {
 public:
  using Lookup = WindowId (*)(WindowId);

  // |owner_of| tells the window that owns another, 0 for none.
  explicit Ownership(Lookup owner_of);

  // Tells the desktop of a browser window, 0 for a window it does not know.
  // Null forgets the last finder.
  void SetDesktopFinder(Lookup finder);

  WindowId OwnerOf(WindowId handle) const;
  // The owner of the owners of |handle|; the window itself without one.
  WindowId FirstOwnerOf(WindowId handle) const;
  // Also through other windows. A window counts as its own.
  bool IsOwnedBy(WindowId handle, WindowId owner) const;

  // That of the window itself or of its nearest owner that is known to have
  // one, else a desktop for the first owner and what it owns.
  WindowId DesktopOf(WindowId handle) const;

 private:
  const Lookup owner_of_;
  Lookup desktop_finder_ = nullptr;
};

}  // namespace luzarix::core::window

#endif  // LUZARIX_CORE_WINDOW_OWNERSHIP_H_
