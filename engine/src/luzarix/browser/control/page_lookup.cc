// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/control/page_lookup.h"

#include "chrome/browser/profiles/profile.h"
#include "chrome/browser/ui/browser_window/public/browser_window_interface.h"
#include "chrome/browser/ui/browser_window/public/profile_browser_collection.h"
#include "chrome/browser/ui/tabs/tab_strip_model.h"
#include "luzarix/browser/control/context_registry.h"

namespace luzarix::control {

BrowserWindowInterface* FindContextWindow(OpenContext& ctx) {
  ProfileBrowserCollection* col =
      ProfileBrowserCollection::GetForProfile(ctx.profile);
  return col ? col->FindTabbedBrowser() : nullptr;
}

content::WebContents* ResolvePage(OpenContext& ctx,
                                  const std::string* page_id) {
  BrowserWindowInterface* window = FindContextWindow(ctx);
  if (!window) {
    return nullptr;
  }
  TabStripModel* strip = window->GetTabStripModel();
  if (!page_id || page_id->empty()) {
    return strip->GetActiveWebContents();
  }
  const auto it = ctx.pages.find(*page_id);
  if (it == ctx.pages.end()) {
    return nullptr;
  }
  for (int i = 0; i < strip->count(); ++i) {
    if (strip->GetWebContentsAt(i) == it->second) {
      return it->second;
    }
  }
  return nullptr;
}

bool IsActiveTab(OpenContext& ctx, content::WebContents* contents) {
  BrowserWindowInterface* window = FindContextWindow(ctx);
  return window &&
         window->GetTabStripModel()->GetActiveWebContents() == contents;
}

}  // namespace luzarix::control
