// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/control/page_events.h"

#include <string>
#include <string_view>
#include <utility>

#include "base/functional/bind.h"
#include "base/functional/callback_helpers.h"
#include "base/strings/utf_string_conversions.h"
#include "chrome/browser/profiles/profile.h"
#include "chrome/browser/ui/browser_window/public/browser_window_interface.h"
#include "chrome/browser/ui/tabs/tab_strip_model.h"
#include "content/public/browser/global_request_id.h"
#include "content/public/browser/navigation_handle.h"
#include "content/public/browser/render_widget_host_view.h"
#include "content/public/browser/web_contents.h"
#include "content/public/browser/web_contents_observer.h"
#include "luzarix/browser/control/context_registry.h"
#include "luzarix/browser/control/cursor_names.h"
#include "luzarix/browser/control/drawn_document.h"
#include "luzarix/browser/control/network_log.h"
#include "luzarix/browser/control/permission_prompts.h"
#include "luzarix/browser/control/tracer_watch.h"
#include "luzarix/browser/hooks/page_cursors.h"
#include "luzarix/browser/window/page_popups.h"
#include "third_party/blink/public/mojom/loader/resource_load_info.mojom.h"
#include "url/gurl.h"

namespace luzarix::control {

// Reports one page.
class PageEvents::Watcher : public content::WebContentsObserver {
 public:
  Watcher(PageEvents& owner, content::WebContents* page, std::string id)
      : content::WebContentsObserver(page),
        owner_(owner),
        id_(std::move(id)),
        prompts_(
            *page,
            base::BindRepeating(&Watcher::OnPrompt, base::Unretained(this))) {
    NoteDrawing();
  }

  const std::string& id() const { return id_; }

  // Says so when the page's view is |view| and its cursor differs from the
  // last.
  void OnCursor(const aura::Window* view, std::string_view cursor) {
    content::RenderWidgetHostView* own =
        web_contents()->GetRenderWidgetHostView();
    if (own && own->GetNativeView() == window::PageWindow(view) &&
        cursor != cursor_) {
      cursor_ = cursor;
      Emit("page.cursor", "cursor", cursor_);
    }
  }

 private:
  void DidFinishNavigation(content::NavigationHandle* handle) override {
    if (handle->IsInPrimaryMainFrame() && handle->HasCommitted() &&
        !handle->IsSameDocument()) {
      NoteDrawing();
      Emit("page.navigated", "url", handle->GetURL().spec());
    }
  }

  void DocumentOnLoadCompletedInPrimaryMainFrame() override {
    Emit("page.loaded", "url", web_contents()->GetLastCommittedURL().spec());
  }

  void TitleWasSet(content::NavigationEntry* entry) override {
    const std::string title = base::UTF16ToUTF8(web_contents()->GetTitle());
    if (title != title_) {
      title_ = title;
      Emit("page.title", "title", title);
    }
  }

  void ResourceLoadComplete(
      content::RenderFrameHost* frame,
      const content::GlobalRequestID& request_id,
      const GURL& original_url,
      const blink::mojom::ResourceLoadInfo& load) override {
    if (IsLogged(*owner_->ctx_, load.final_url)) {
      owner_->registry_->emitter().Run(
          "network.request",
          NetworkRequestValue(owner_->ctx_->profile_id, id_, load));
    }
  }

  // Deletes |this|.
  void WebContentsDestroyed() override { owner_->OnClosed(web_contents()); }

  // Has the page's document tell when it draws for the first time: a press that
  // comes later must not wait for the answer (PageInput).
  void NoteDrawing() {
    WhenDrawn(*web_contents()->GetPrimaryMainFrame(), base::DoNothing());
  }

  void OnPrompt(base::DictValue prompt) {
    prompt.Set("profile", owner_->ctx_->profile_id);
    prompt.Set("page", id_);
    owner_->registry_->emitter().Run("dialog.opened", std::move(prompt));
  }

  void Emit(std::string method, std::string_view key, std::string value) {
    owner_->registry_->emitter().Run(
        std::move(method), base::DictValue()
                               .Set("profile", owner_->ctx_->profile_id)
                               .Set("page", id_)
                               .Set(key, std::move(value)));
  }

  const raw_ref<PageEvents> owner_;
  const std::string id_;
  std::string title_;
  std::string cursor_ = "default";
  PermissionPrompts prompts_;
};

PageEvents::PageEvents(ContextRegistry& registry, OpenContext& ctx)
    : registry_(registry),
      ctx_(ctx),
      cursors_(hooks::WatchPageCursors(
          base::BindRepeating(&PageEvents::OnCursor, base::Unretained(this)))) {
  tracker_.Init();
}

PageEvents::~PageEvents() = default;

bool PageEvents::ShouldTrackBrowser(BrowserWindowInterface* browser) {
  return browser->GetProfile() == ctx_->profile;
}

void PageEvents::OnTabStripModelChanged(
    TabStripModel* strip,
    const TabStripModelChange& change,
    const TabStripSelectionChange& selection) {
  if (change.type() == TabStripModelChange::kInserted) {
    for (const auto& inserted : change.GetInsert()->contents) {
      Follow(inserted.contents,
             strip->GetActiveWebContents() == inserted.contents);
    }
  } else if (change.type() == TabStripModelChange::kReplaced) {
    Follow(change.GetReplace()->new_contents,
           strip->GetActiveWebContents() == change.GetReplace()->new_contents);
  }
}

// A tab moved to another window is inserted again: it stays the same page.
void PageEvents::Follow(content::WebContents* page, bool active) {
  if (watchers_.contains(page)) {
    return;
  }
  watchers_[page] = std::make_unique<Watcher>(
      *this, page, registry_->EnsurePageId(*ctx_, page));
  registry_->emitter().Run(
      "page.created",
      base::DictValue()
          .Set("profile", ctx_->profile_id)
          .Set("page", registry_->BuildPageInfo(*ctx_, page, active)));
}

void PageEvents::OnCursor(const aura::Window* view,
                          ui::mojom::CursorType type) {
  for (const auto& [page, watcher] : watchers_) {
    watcher->OnCursor(view, CursorName(type));
  }
}

void PageEvents::OnClosed(content::WebContents* page) {
  const auto found = watchers_.find(page);
  if (found == watchers_.end()) {
    return;
  }
  const std::string id = found->second->id();
  watchers_.erase(found);
  ctx_->pages.erase(id);
  ctx_->tracer_revisions.erase(id);
  ctx_->watches.erase(id);
  registry_->emitter().Run(
      "page.closed",
      base::DictValue().Set("profile", ctx_->profile_id).Set("page", id));
}

}  // namespace luzarix::control
