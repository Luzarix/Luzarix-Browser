// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/core/window/activation.h"

#include <algorithm>

namespace luzarix::core::window {

Activation::Activation() = default;

Activation::~Activation() = default;

void Activation::Add(WindowId window, WindowId desktop) {
  if (!Find(window)) {
    entries_.push_back({window, desktop, false});
  }
}

WindowId Activation::Enter(WindowId window, WindowId desktop) {
  if (IsActive(window)) {
    return 0;
  }
  WindowId before = 0;
  for (Entry& entry : entries_) {
    if (entry.desktop == desktop && entry.active) {
      entry.active = false;
      before = entry.window;
    }
  }
  Remove(window);
  entries_.insert(entries_.begin(), {window, desktop, true});
  return before;
}

void Activation::Leave(WindowId window) {
  for (Entry& entry : entries_) {
    if (entry.window == window) {
      entry.active = false;
    }
  }
}

void Activation::Remove(WindowId window) {
  std::erase_if(entries_, [window](const Entry& entry) {
    return entry.window == window;
  });
}

bool Activation::IsActive(WindowId window) const {
  const Entry* const entry = Find(window);
  return entry && entry->active;
}

std::vector<WindowId> Activation::After(WindowId window) const {
  std::vector<WindowId> next;
  if (const Entry* const own = Find(window)) {
    for (const Entry& entry : entries_) {
      if (entry.desktop == own->desktop && entry.window != window) {
        next.push_back(entry.window);
      }
    }
  }
  return next;
}

const Activation::Entry* Activation::Find(WindowId window) const {
  const auto found = std::ranges::find(entries_, window, &Entry::window);
  return found == entries_.end() ? nullptr : &*found;
}

}  // namespace luzarix::core::window
