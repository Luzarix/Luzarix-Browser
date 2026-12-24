// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/capture/popup_layers.h"

#include <algorithm>
#include <iterator>
#include <optional>
#include <utility>

#include "base/functional/bind.h"
#include "content/public/browser/render_widget_host_view.h"
#include "luzarix/browser/capture/popup_capture.h"
#include "luzarix/browser/window/page_popups.h"
#include "luzarix/core/frames/overlay.h"
#include "luzarix/core/frames/window_stack.h"
#include "ui/gfx/geometry/rect.h"

namespace luzarix::capture {

namespace {

core::frames::WindowPlace ToPlace(const gfx::Rect& bounds) {
  return {bounds.x(), bounds.y(), bounds.width(), bounds.height()};
}

}  // namespace

PopupLayers::PopupLayers(content::RenderWidgetHostView* page,
                         base::TimeDelta period,
                         base::RepeatingClosure changed,
                         Painted painted)
    : page_(page),
      period_(period),
      changed_(std::move(changed)),
      painted_(std::move(painted)),
      watch_(page->GetNativeView(),
             base::BindRepeating(&PopupLayers::OnPopupsChanged,
                                 base::Unretained(this))) {}

PopupLayers::~PopupLayers() = default;

void PopupLayers::Resize(const gfx::Size& size) {
  size_ = size;
  stack_.Reset();
  Follow();
}

std::vector<core::frames::FrameRect> PopupLayers::Draw(
    base::span<uint8_t> picture) {
  std::vector<core::frames::Overlay> overlays;
  for (const std::unique_ptr<PopupCapture>& layer : layers_) {
    overlays.push_back(layer->picture());
  }
  return stack_.Draw(picture, static_cast<uint32_t>(size_.width()),
                     static_cast<uint32_t>(size_.height()), overlays);
}

void PopupLayers::OnPopupsChanged() {
  const bool covered = !empty();
  Follow();
  if (covered || !empty()) {
    changed_.Run();
  }
}

void PopupLayers::Follow() {
  const core::frames::WindowPlace page = ToPlace(page_->GetViewBounds());
  std::vector<std::unique_ptr<PopupCapture>> layers;
  std::vector<window::PagePopup> open = window::OpenPanels(page_);
  std::ranges::copy(window::OpenPopups(page_), std::back_inserter(open));
  for (const window::PagePopup& popup : open) {
    const std::optional<core::frames::WindowPlace> place =
        core::frames::PlaceInFrame(ToPlace(popup.bounds), page, size_.width());
    if (!place) {
      continue;
    }
    auto known = std::ranges::find_if(
        layers_, [&popup](const std::unique_ptr<PopupCapture>& layer) {
          return layer && layer->root() == popup.root;
        });
    std::unique_ptr<PopupCapture> layer =
        known != layers_.end()
            ? std::move(*known)
            : std::make_unique<PopupCapture>(popup, period_, painted_);
    layer->Place(gfx::Rect(place->x, place->y, place->width, place->height));
    layers.push_back(std::move(layer));
  }
  layers_ = std::move(layers);
}

}  // namespace luzarix::capture
