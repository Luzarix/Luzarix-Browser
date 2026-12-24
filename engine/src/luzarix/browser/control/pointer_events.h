// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_CONTROL_POINTER_EVENTS_H_
#define LUZARIX_BROWSER_CONTROL_POINTER_EVENTS_H_

#include <optional>
#include <string>

#include "base/memory/ref_counted.h"
#include "base/memory/weak_ptr.h"
#include "base/values.h"
#include "ui/gfx/geometry/point_f.h"

namespace content {
class WebContents;
}

namespace luzarix::control {

// The one pointer of a context, as input of the API left it.
struct Pointer : base::RefCounted<Pointer> {
  Pointer();
  Pointer(const Pointer&) = delete;
  Pointer& operator=(const Pointer&) = delete;

  // The buttons down (ui::EF_*_MOUSE_BUTTON).
  int held = 0;
  // Where it is: the page and the point in it.
  base::WeakPtr<content::WebContents> page;
  gfx::PointF at;

 private:
  friend class base::RefCounted<Pointer>;
  ~Pointer();
};

// The modifier keys an event of lba/1 names (ui::EF_SHIFT_DOWN ...).
int ModifierFlags(const base::DictValue& event);
// Its `x` and `y`.
gfx::PointF PointOf(const base::DictValue& event);

// Play a `mouse` and a `wheel` event into |page|, which has a view; what is
// wrong with it, or nothing when it was played.
std::optional<std::string> PlayMouse(content::WebContents& page,
                                     const base::DictValue& event,
                                     Pointer& pointer);
std::optional<std::string> PlayWheel(content::WebContents& page,
                                     const base::DictValue& event,
                                     Pointer& pointer);

}  // namespace luzarix::control

#endif  // LUZARIX_BROWSER_CONTROL_POINTER_EVENTS_H_
