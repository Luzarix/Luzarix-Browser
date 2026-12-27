// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_CONTROL_HIDDEN_STYLES_H_
#define LUZARIX_BROWSER_CONTROL_HIDDEN_STYLES_H_

#include "luzarix/common/mojom/page_script.mojom.h"
#include "mojo/public/cpp/bindings/remote_set.h"

namespace content {
class WebContents;
}

namespace luzarix::control {

// The styles of a page that is not shown. It draws nothing, so nothing brings
// them up to date, and an icon from another file (`<svg><use href="a.svg#b">`)
// holds the page's `load` back until something does: in Chrome too, where a tab
// opened behind another one goes on loading until it is shown.
class HiddenStyles {
 public:
  HiddenStyles();
  HiddenStyles(const HiddenStyles&) = delete;
  HiddenStyles& operator=(const HiddenStyles&) = delete;
  ~HiddenStyles();

  // Has every frame of |page| lay itself out, as a script of the page has by
  // reading a size. The page's own scripts see nothing of it.
  void Update(content::WebContents& page);

 private:
  mojo::AssociatedRemoteSet<mojom::PageScript> frames_;
};

}  // namespace luzarix::control

#endif  // LUZARIX_BROWSER_CONTROL_HIDDEN_STYLES_H_
