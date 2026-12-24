// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/control/page_lookup.h"

#include <utility>

#include "chrome/browser/profiles/profile.h"
#include "chrome/browser/ui/browser_window/public/browser_window_interface.h"
#include "chrome/browser/ui/browser_window/public/create_browser_window.h"
#include "chrome/browser/ui/browser_window/public/profile_browser_collection.h"
#include "chrome/browser/ui/tabs/tab_strip_model.h"
#include "luzarix/browser/control/context_registry.h"
#include "ui/base/base_window.h"

namespace luzarix::control {

BrowserWindowInterface* FindContextWindow(OpenContext& ctx) {
  ProfileBrowserCollection* col =
      ProfileBrowserCollection::GetForProfile(ctx.profile);
  return col ? col->FindTabbedBrowser() : nullptr;
}

BrowserWindowInterface* EnsureContextWindow(OpenContext& ctx) {
  if (BrowserWindowInterface* window = FindContextWindow(ctx)) {
    return window;
  }
  BrowserWindowCreateParams params(*ctx.profile, /*from_user_gesture=*/false);
  params.should_trigger_session_restore = false;
  BrowserWindowInterface* window = CreateBrowserWindow(std::move(params));
  if (window && window->GetWindow()) {
    window->GetWindow()->Show();
  }
  return window;
}

BrowserWindowInterface* FindPageWindow(OpenContext& ctx,
                                       const content::WebContents* page) {
  BrowserWindowInterface* found = nullptr;
  if (ProfileBrowserCollection* windows =
          ProfileBrowserCollection::GetForProfile(ctx.profile)) {
    windows->ForEach([&](BrowserWindowInterface* window) {
      if (window->GetTabStripModel()->GetIndexOfWebContents(page) !=
          TabStripModel::kNoTab) {
        found = window;
      }
      return !found;
    });
  }
  return found;
}

content::WebContents* ResolvePage(OpenContext& ctx,
                                  const std::string* page_id) {
  if (!page_id || page_id->empty()) {
    BrowserWindowInterface* window = FindContextWindow(ctx);
    return window ? window->GetTabStripModel()->GetActiveWebContents()
                  : nullptr;
  }
  const auto page = ctx.pages.find(*page_id);
  return page != ctx.pages.end() && FindPageWindow(ctx, page->second)
             ? page->second
             : nullptr;
}

bool IsActiveTab(OpenContext& ctx, content::WebContents* contents) {
  BrowserWindowInterface* window = FindPageWindow(ctx, contents);
  return window &&
         window->GetTabStripModel()->GetActiveWebContents() == contents;
}

}  // namespace luzarix::control
