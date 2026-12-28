// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/core/window/ownership.h"

namespace luzarix::core::window {

Ownership::Ownership(Lookup owner_of) : owner_of_(owner_of) {}

void Ownership::SetDesktopFinder(Lookup finder) {
  desktop_finder_ = finder;
}

WindowId Ownership::OwnerOf(WindowId handle) const {
  return owner_of_(handle);
}

WindowId Ownership::FirstOwnerOf(WindowId handle) const {
  while (const WindowId owner = owner_of_(handle)) {
    handle = owner;
  }
  return handle;
}

bool Ownership::IsOwnedBy(WindowId handle, WindowId owner) const {
  while (handle && handle != owner) {
    handle = owner_of_(handle);
  }
  return handle != 0;
}

WindowId Ownership::DesktopOf(WindowId handle) const {
  for (WindowId each = handle; each; each = owner_of_(each)) {
    const WindowId known = desktop_finder_ ? desktop_finder_(each) : 0;
    if (known) {
      return known;
    }
  }
  return FirstOwnerOf(handle);
}

}  // namespace luzarix::core::window
