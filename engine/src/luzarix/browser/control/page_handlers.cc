// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/control/page_handlers.h"

#include <optional>
#include <string>
#include <utility>

#include "base/time/time.h"
#include "base/timer/timer.h"
#include "chrome/browser/ui/browser_tabstrip.h"
#include "chrome/browser/ui/browser_window/public/browser_window_interface.h"
#include "chrome/browser/ui/browser_window/public/profile_browser_collection.h"
#include "chrome/browser/ui/tabs/tab_strip_model.h"
#include "content/public/browser/navigation_controller.h"
#include "content/public/browser/navigation_entry.h"
#include "content/public/browser/web_contents.h"
#include "content/public/browser/web_contents_observer.h"
#include "luzarix/browser/control/isolated_eval.h"
#include "net/http/http_response_headers.h"
#include "url/gurl.h"

namespace luzarix::control {

namespace {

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

class LoadWaiter : public content::WebContentsObserver {
 public:
  using DoneCallback = base::OnceCallback<void(content::WebContents*)>;

  LoadWaiter(content::WebContents* contents,
             base::TimeDelta timeout,
             DoneCallback done)
      : content::WebContentsObserver(contents), done_(std::move(done)) {
    timer_.Start(FROM_HERE, timeout,
                 base::BindOnce(&LoadWaiter::Finish, base::Unretained(this)));
    if (!contents->IsLoading()) {
      base::SequencedTaskRunner::GetCurrentDefault()->PostTask(
          FROM_HERE,
          base::BindOnce(&LoadWaiter::Finish, base::Unretained(this)));
    }
  }

 private:
  void DidStopLoading() override { Finish(); }
  void WebContentsDestroyed() override { Finish(); }

  void Finish() {
    timer_.Stop();
    content::WebContents* current = web_contents();
    Observe(nullptr);
    auto cb = std::move(done_);
    delete this;
    std::move(cb).Run(current);
  }

  base::OneShotTimer timer_;
  DoneCallback done_;
};

void HandlePagesList(ContextRegistry& registry,
                     OpenContext& ctx,
                     RpcReplyCallback reply) {
  base::ListValue pages;
  if (BrowserWindowInterface* window = FindContextWindow(ctx)) {
    TabStripModel* strip = window->GetTabStripModel();
    for (int i = 0; i < strip->count(); ++i) {
      pages.Append(registry.BuildPageInfo(ctx, strip->GetWebContentsAt(i),
                                          i == strip->active_index()));
    }
  }
  std::move(reply).Run(base::DictValue().Set("pages", std::move(pages)));
}

void HandlePagesOpen(ContextRegistry& registry,
                     OpenContext& ctx,
                     const base::DictValue& params,
                     RpcReplyCallback reply,
                     RpcErrorCallback fail) {
  BrowserWindowInterface* window = FindContextWindow(ctx);
  if (!window) {
    std::move(fail).Run("invalid_state", "context has no browser window");
    return;
  }
  const std::string* raw_url = params.FindString("url");
  const GURL url(raw_url && !raw_url->empty() ? *raw_url : "about:blank");
  const bool foreground = !params.FindBool("background").value_or(false);
  content::WebContents* tab =
      chrome::AddAndReturnTabAt(window, url, -1, foreground);
  if (!tab) {
    std::move(fail).Run("internal_error", "could not open tab");
    return;
  }
  registry.EnsurePageId(ctx, tab);
  const int timeout_ms = params.FindInt("timeout_ms").value_or(30000);
  new LoadWaiter(
      tab, base::Milliseconds(timeout_ms),
      base::BindOnce(
          [](ContextRegistry* reg, std::string profile_id, RpcReplyCallback cb,
             RpcErrorCallback err, content::WebContents* loaded) {
            OpenContext* current = reg->Find(profile_id);
            if (!current || !loaded) {
              std::move(err).Run("navigation_failed", "tab closed during load");
              return;
            }
            std::move(cb).Run(reg->BuildPageInfo(
                *current, loaded, IsActiveTab(*current, loaded)));
          },
          &registry, ctx.profile_id, std::move(reply), std::move(fail)));
}

void HandlePagesNavigate(ContextRegistry& registry,
                         OpenContext& ctx,
                         const base::DictValue& params,
                         RpcReplyCallback reply,
                         RpcErrorCallback fail) {
  const std::string* raw_url = params.FindString("url");
  content::WebContents* tab = ResolvePage(ctx, params.FindString("page"));
  if (!raw_url || !tab) {
    std::move(fail).Run(tab ? "invalid_argument" : "not_found",
                        tab ? "missing url" : "page not found");
    return;
  }
  const GURL url(*raw_url);
  if (!url.is_valid()) {
    std::move(fail).Run("invalid_argument", "invalid url");
    return;
  }
  tab->GetController().LoadURL(url, content::Referrer(),
                               ui::PAGE_TRANSITION_TYPED, std::string());
  const int timeout_ms = params.FindInt("timeout_ms").value_or(30000);
  new LoadWaiter(
      tab, base::Milliseconds(timeout_ms),
      base::BindOnce(
          [](ContextRegistry* reg, std::string profile_id, RpcReplyCallback cb,
             RpcErrorCallback err, content::WebContents* loaded) {
            OpenContext* current = reg->Find(profile_id);
            if (!current || !loaded) {
              std::move(err).Run("navigation_failed", "page closed");
              return;
            }
            base::DictValue out;
            out.Set("page", reg->BuildPageInfo(*current, loaded,
                                               IsActiveTab(*current, loaded)));
            if (auto* entry = loaded->GetController().GetLastCommittedEntry();
                entry && entry->GetHttpStatusCode() > 0) {
              out.Set("status", entry->GetHttpStatusCode());
            }
            std::move(cb).Run(std::move(out));
          },
          &registry, ctx.profile_id, std::move(reply), std::move(fail)));
}

void HandleScriptEvaluate(OpenContext& ctx,
                          const base::DictValue& params,
                          RpcReplyCallback reply,
                          RpcErrorCallback fail) {
  const std::string* expression = params.FindString("expression");
  content::WebContents* tab = ResolvePage(ctx, params.FindString("page"));
  if (!expression || !tab) {
    std::move(fail).Run(tab ? "invalid_argument" : "not_found",
                        tab ? "missing expression" : "page not found");
    return;
  }
  const std::string* world = params.FindString("world");
  const bool isolated = !world || *world != "main";
  const bool await_promise = params.FindBool("await_promise").value_or(true);
  const int timeout_ms = params.FindInt("timeout_ms").value_or(30000);
  EvaluateInPage(tab, *expression, isolated, await_promise,
                 base::Milliseconds(timeout_ms), std::move(reply));
}

}  // namespace

bool DispatchPageMethod(ContextRegistry& registry,
                        std::string_view method,
                        const base::DictValue& params,
                        RpcReplyCallback reply,
                        RpcErrorCallback fail) {
  if (method != "pages.list" && method != "pages.open" &&
      method != "pages.navigate" && method != "script.evaluate") {
    return false;
  }
  const std::string* profile_id = params.FindString("profile");
  OpenContext* ctx = profile_id ? registry.Find(*profile_id) : nullptr;
  if (!ctx) {
    std::move(fail).Run("not_found", "unknown context");
    return true;
  }
  if (method == "pages.list") {
    HandlePagesList(registry, *ctx, std::move(reply));
  } else if (method == "pages.open") {
    HandlePagesOpen(registry, *ctx, params, std::move(reply), std::move(fail));
  } else if (method == "pages.navigate") {
    HandlePagesNavigate(registry, *ctx, params, std::move(reply),
                        std::move(fail));
  } else {
    HandleScriptEvaluate(*ctx, params, std::move(reply), std::move(fail));
  }
  return true;
}

}  // namespace luzarix::control
