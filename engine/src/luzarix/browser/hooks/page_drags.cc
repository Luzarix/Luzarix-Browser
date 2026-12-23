// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/hooks/page_drags.h"

namespace luzarix::hooks {

namespace {

constinit PageDragSource g_source;

}  // namespace

void SetPageDragSource(const PageDragSource& source) {
  g_source = source;
}

bool DragsInside(const aura::Window* root) {
  return g_source.inside && g_source.inside(root);
}

gfx::Point DragPointer(const gfx::Point& cursor) {
  return g_source.pointer ? g_source.pointer().value_or(cursor) : cursor;
}

}  // namespace luzarix::hooks
