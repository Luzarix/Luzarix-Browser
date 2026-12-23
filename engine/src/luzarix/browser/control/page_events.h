// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_CONTROL_PAGE_EVENTS_H_
#define LUZARIX_BROWSER_CONTROL_PAGE_EVENTS_H_

#include <map>
#include <memory>

#include "base/memory/raw_ptr.h"
#include "base/memory/raw_ref.h"
#include "chrome/browser/ui/browser_tab_strip_tracker.h"
#include "chrome/browser/ui/browser_tab_strip_tracker_delegate.h"
#include "chrome/browser/ui/tabs/tab_strip_model_observer.h"

namespace content {
class WebContents;
}

namespace luzarix::control {

class ContextRegistry;
struct OpenContext;

// The page events of one context (lba/1 `page.created`, `page.closed`,
// `page.navigated`, `page.loaded`, `page.title`): follows the tabs of all its
// windows, whoever opens or closes them, and drops closed pages from it.
class PageEvents : public TabStripModelObserver,
                   public BrowserTabStripTrackerDelegate {
 public:
  PageEvents(ContextRegistry& registry, OpenContext& ctx);
  PageEvents(const PageEvents&) = delete;
  PageEvents& operator=(const PageEvents&) = delete;
  ~PageEvents() override;

 private:
  class Watcher;

  // BrowserTabStripTrackerDelegate:
  bool ShouldTrackBrowser(BrowserWindowInterface* browser) override;
  // TabStripModelObserver:
  void OnTabStripModelChanged(
      TabStripModel* strip,
      const TabStripModelChange& change,
      const TabStripSelectionChange& selection) override;

  void Follow(content::WebContents* page, bool active);
  void OnClosed(content::WebContents* page);

  const raw_ref<ContextRegistry> registry_;
  const raw_ref<OpenContext> ctx_;
  std::map<content::WebContents*, std::unique_ptr<Watcher>> watchers_;
  BrowserTabStripTracker tracker_{this, this};
};

}  // namespace luzarix::control

#endif  // LUZARIX_BROWSER_CONTROL_PAGE_EVENTS_H_
