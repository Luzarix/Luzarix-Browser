// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/control/page_navigation.h"

#include <string>
#include <utility>

#include "base/functional/bind.h"
#include "chrome/browser/ui/browser_tabstrip.h"
#include "chrome/browser/ui/browser_window/public/browser_window_interface.h"
#include "content/public/browser/navigation_controller.h"
#include "content/public/browser/reload_type.h"
#include "content/public/browser/web_contents.h"
#include "content/public/common/referrer.h"
#include "luzarix/browser/control/insecure_sites.h"
#include "luzarix/browser/control/page_load.h"
#include "luzarix/browser/control/page_lookup.h"
#include "luzarix/browser/input/window_focus.h"
#include "net/base/net_errors.h"
#include "ui/base/page_transition_types.h"
#include "url/gurl.h"

namespace luzarix::control {

namespace {

// How an outcome is reported: the page alone (`pages.open`) or a
// `NavigationResult`.
enum class Answer { kPage, kNavigation };

void Report(ContextRegistry* registry,
            std::string profile_id,
            Answer answer,
            RpcReplyCallback reply,
            RpcErrorCallback fail,
            PageLoad::Outcome outcome) {
  OpenContext* ctx = registry->Find(profile_id);
  if (!ctx || !outcome.page) {
    std::move(fail).Run("navigation_failed", "the page was closed");
    return;
  }
  if (outcome.crashed) {
    std::move(fail).Run("navigation_failed", "the page crashed");
    return;
  }
  if (outcome.timed_out) {
    std::move(fail).Run("timeout", "the page did not load in time");
    return;
  }
  if (outcome.download) {
    std::move(fail).Run("navigation_failed", "the address is a download");
    return;
  }
  if (AsksAboutInsecureSite(*outcome.page)) {
    std::move(fail).Run("navigation_failed",
                        "the site has no secure connection (HTTPS): the page "
                        "asks whether to go on (dialogs.answer)");
    return;
  }
  if (outcome.error != net::OK) {
    std::move(fail).Run("navigation_failed", net::ErrorToString(outcome.error));
    return;
  }
  base::DictValue page = registry->BuildPageInfo(
      *ctx, outcome.page, IsActiveTab(*ctx, outcome.page));
  if (answer == Answer::kPage) {
    std::move(reply).Run(std::move(page));
    return;
  }
  base::DictValue out;
  out.Set("page", std::move(page));
  if (outcome.status > 0) {
    out.Set("status", outcome.status);
  }
  std::move(reply).Run(std::move(out));
}

void WatchLoad(PageCall& call,
               content::WebContents* page,
               bool already_started,
               Answer answer) {
  PageLoad::Watch(
      page, UntilOf(*call.params), TimeoutOf(*call.params), already_started,
      base::BindOnce(&Report, &*call.registry, call.ctx->profile_id, answer,
                     std::move(call.reply), std::move(call.fail)));
}

}  // namespace

void OpenPage(PageCall call) {
  const std::string* raw_url = call.params->FindString("url");
  const GURL url(raw_url && !raw_url->empty() ? *raw_url : "about:blank");
  if (!url.is_valid()) {
    std::move(call.fail).Run("invalid_params", "invalid url");
    return;
  }
  // Closing the last tab closed the window: a new one, as Chrome opens it.
  BrowserWindowInterface* window = EnsureContextWindow(*call.ctx);
  const bool foreground = !call.params->FindBool("background").value_or(false);
  content::WebContents* page =
      window ? chrome::AddAndReturnTabAt(window, url, -1, foreground) : nullptr;
  if (!page) {
    std::move(call.fail).Run("internal_error", "could not open a tab");
    return;
  }
  if (foreground) {
    input::ActInPage(page);
  }
  WatchLoad(call, page, /*already_started=*/true, Answer::kPage);
}

void NavigatePage(PageCall call) {
  const std::string* raw_url = call.params->FindString("url");
  const GURL url(raw_url ? *raw_url : std::string());
  if (!url.is_valid()) {
    std::move(call.fail).Run("invalid_params", "invalid url");
    return;
  }
  content::Referrer referrer;
  if (const std::string* from = call.params->FindString("referrer")) {
    referrer.url = GURL(*from);
  }
  content::WebContents* page = call.page;
  // As the address bar does with an entered address: it gives the keyboard,
  // which it has in an empty tab, to the page.
  if (IsActiveTab(*call.ctx, page)) {
    page->Focus();
  }
  WatchLoad(call, page, /*already_started=*/false, Answer::kNavigation);
  page->GetController().LoadURL(url, referrer, ui::PAGE_TRANSITION_TYPED,
                                std::string());
}

void ReloadPage(PageCall call) {
  const bool fresh = call.params->FindBool("ignore_cache").value_or(false);
  content::WebContents* page = call.page;
  WatchLoad(call, page, /*already_started=*/false, Answer::kNavigation);
  page->GetController().Reload(fresh ? content::ReloadType::BYPASSING_CACHE
                                     : content::ReloadType::NORMAL,
                               /*check_for_repost=*/false);
}

void GoBack(PageCall call) {
  content::NavigationController& history = call.page->GetController();
  if (!history.CanGoBack()) {
    std::move(call.fail).Run("invalid_state", "the page has no earlier entry");
    return;
  }
  WatchLoad(call, call.page, /*already_started=*/false, Answer::kNavigation);
  history.GoBack();
}

void GoForward(PageCall call) {
  content::NavigationController& history = call.page->GetController();
  if (!history.CanGoForward()) {
    std::move(call.fail).Run("invalid_state", "the page has no later entry");
    return;
  }
  WatchLoad(call, call.page, /*already_started=*/false, Answer::kNavigation);
  history.GoForward();
}

}  // namespace luzarix::control
