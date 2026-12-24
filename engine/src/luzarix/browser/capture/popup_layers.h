// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_CAPTURE_POPUP_LAYERS_H_
#define LUZARIX_BROWSER_CAPTURE_POPUP_LAYERS_H_

#include <cstdint>
#include <memory>
#include <vector>

#include "base/containers/span.h"
#include "base/functional/callback.h"
#include "base/memory/raw_ptr.h"
#include "base/time/time.h"
#include "luzarix/browser/window/popup_watch.h"
#include "luzarix/core/frames/overlay_stack.h"
#include "luzarix/core/frames/ring_writer.h"
#include "ui/gfx/geometry/size.h"

namespace content {
class RenderWidgetHostView;
}

namespace luzarix::capture {

class PopupCapture;

// The windows open in front of a page - its own popup, the menus, suggestions
// and bubbles of the browser -, captured beside it and drawn over its pictures
// as they cover each other on the screen.
class PopupLayers {
 public:
  // The picture of one of them changed.
  using Painted = base::RepeatingCallback<void(base::TimeTicks captured)>;

  // |changed|: another window is in front, or one is at another place.
  PopupLayers(content::RenderWidgetHostView* page,
              base::TimeDelta period,
              base::RepeatingClosure changed,
              Painted painted);
  PopupLayers(const PopupLayers&) = delete;
  PopupLayers& operator=(const PopupLayers&) = delete;
  ~PopupLayers();

  // The page's frames are of |size| from now on.
  void Resize(const gfx::Size& size);

  // Nothing covers the page.
  bool empty() const { return layers_.empty(); }

  // Draws them over |picture|, a frame of the page alone. Returns the parts of
  // the frame they changed since the last one.
  std::vector<core::frames::FrameRect> Draw(base::span<uint8_t> picture);

 private:
  void OnPopupsChanged();
  // Takes the windows open now, at their places in the frame.
  void Follow();

  const raw_ptr<content::RenderWidgetHostView> page_;
  const base::TimeDelta period_;
  const base::RepeatingClosure changed_;
  const Painted painted_;
  gfx::Size size_;
  // The lowest first.
  std::vector<std::unique_ptr<PopupCapture>> layers_;
  core::frames::OverlayStack stack_;
  window::PopupWatch watch_;
};

}  // namespace luzarix::capture

#endif  // LUZARIX_BROWSER_CAPTURE_POPUP_LAYERS_H_
