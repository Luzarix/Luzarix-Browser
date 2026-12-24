// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_CORE_WINDOW_ACTIVATION_H_
#define LUZARIX_CORE_WINDOW_ACTIVATION_H_

#include <cstdint>
#include <vector>

namespace luzarix::core::window {

// A window or a desktop, however the platform names it; 0 is none.
using WindowId = uintptr_t;

// Which windows are active when no window manager says so. Each desktop has one
// active window at most: its page alone has the focus. Desktops know nothing
// of each other.
class Activation {
 public:
  Activation();
  Activation(const Activation&) = delete;
  Activation& operator=(const Activation&) = delete;
  ~Activation();

  // |window| appeared on |desktop|, behind those that were active before.
  void Add(WindowId window, WindowId desktop);

  // |window| is the active one of |desktop| now. Returns the one that was; 0
  // when there was none, or it is the same.
  WindowId Enter(WindowId window, WindowId desktop);

  // |window| is not active any more, and nothing took its place.
  void Leave(WindowId window);

  // |window| is gone.
  void Remove(WindowId window);

  bool IsActive(WindowId window) const;

  // The other windows on the desktop of |window|, in the order they are to
  // become active after it: the one that was active last comes first.
  std::vector<WindowId> After(WindowId window) const;

 private:
  struct Entry {
    WindowId window = 0;
    WindowId desktop = 0;
    bool active = false;
  };

  const Entry* Find(WindowId window) const;

  // The last active first.
  std::vector<Entry> entries_;
};

}  // namespace luzarix::core::window

#endif  // LUZARIX_CORE_WINDOW_ACTIVATION_H_
