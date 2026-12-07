// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/dev/shown_page.h"

#include <memory>

#include "content/public/browser/render_view_host.h"
#include "content/public/browser/render_widget_host.h"
#include "content/public/browser/render_widget_host_iterator.h"
#include "content/public/browser/render_widget_host_view.h"
#include "content/public/browser/visibility.h"
#include "content/public/browser/web_contents.h"

namespace luzarix::dev {

content::RenderWidgetHostView* ShownPageView() {
  content::WebContents* contents = ShownWebContents();
  return contents ? contents->GetRenderWidgetHostView() : nullptr;
}

content::WebContents* ShownWebContents() {
  std::unique_ptr<content::RenderWidgetHostIterator> hosts =
      content::RenderWidgetHost::GetRenderWidgetHosts();
  while (content::RenderWidgetHost* host = hosts->GetNextHost()) {
    content::RenderViewHost* view_host = content::RenderViewHost::From(host);
    content::WebContents* contents =
        view_host ? content::WebContents::FromRenderViewHost(view_host)
                  : nullptr;
    if (contents && contents->GetVisibility() == content::Visibility::VISIBLE &&
        contents->GetRenderWidgetHostView()) {
      return contents;
    }
  }
  return nullptr;
}

}  // namespace luzarix::dev
