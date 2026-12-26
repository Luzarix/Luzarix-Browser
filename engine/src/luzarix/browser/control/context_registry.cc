// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/control/context_registry.h"

#include <array>
#include <cstdint>
#include <optional>
#include <utility>

#include "base/strings/stringprintf.h"
#include "base/strings/utf_string_conversions.h"
#include "chrome/browser/browser_process.h"
#include "chrome/browser/prefs/session_startup_pref.h"
#include "chrome/browser/profiles/keep_alive/profile_keep_alive_types.h"
#include "chrome/browser/profiles/keep_alive/scoped_profile_keep_alive.h"
#include "chrome/browser/profiles/profile.h"
#include "chrome/browser/profiles/profile_manager.h"
#include "chrome/browser/sessions/session_restore.h"
#include "chrome/browser/ui/browser_tabstrip.h"
#include "chrome/browser/ui/browser_window/public/browser_window_interface.h"
#include "chrome/browser/ui/startup/startup_tab.h"
#include "chrome/browser/ui/tabs/tab_strip_model.h"
#include "chrome/common/pref_names.h"
#include "components/language/core/browser/pref_names.h"
#include "components/prefs/pref_service.h"
#include "content/public/browser/web_contents.h"
#include "luzarix/browser/control/cdp_connections.h"
#include "luzarix/browser/control/chrome_defaults.h"
#include "luzarix/browser/control/closed_windows.h"
#include "luzarix/browser/control/context_downloads.h"
#include "luzarix/browser/control/continuity_digest.h"
#include "luzarix/browser/control/frames_handlers.h"
#include "luzarix/browser/control/open_request.h"
#include "luzarix/browser/control/page_events.h"
#include "luzarix/browser/control/page_lookup.h"
#include "luzarix/browser/control/tracer_watch.h"
#include "luzarix/browser/control/worker_requests.h"
#include "luzarix/browser/model/context_models.h"
#include "luzarix/browser/profile/data_key_provider.h"
#include "luzarix/browser/profile/host_data_key.h"
#include "luzarix/browser/profile/profile_context_options.h"
#include "luzarix/browser/profile_extensions/extension_watcher.h"
#include "ui/base/base_window.h"
#include "url/gurl.h"

namespace luzarix::control {

OpenContext::OpenContext() = default;
OpenContext::~OpenContext() = default;

ContextRegistry::ContextRegistry(RpcEventCallback emit_event)
    : emit_event_(std::move(emit_event)) {
  closed_windows_ = std::make_unique<ClosedWindowsWatcher>(base::BindRepeating(
      &ContextRegistry::OnLastWindowClosed, weak_factory_.GetWeakPtr()));
}

ContextRegistry::~ContextRegistry() = default;

OpenContext* ContextRegistry::Find(const std::string& profile_id) const {
  const auto found = contexts_.find(profile_id);
  return found != contexts_.end() ? found->second.get() : nullptr;
}

std::string ContextRegistry::ProfileIdForPath(
    const base::FilePath& profile_path) const {
  const base::FilePath canonical =
      profile_path.NormalizePathSeparators().StripTrailingSeparators();
  for (const auto& [id, ctx] : contexts_) {
    if (ctx->profile_path.NormalizePathSeparators().StripTrailingSeparators() ==
        canonical) {
      return id;
    }
  }
  return std::string();
}

bool ContextRegistry::Dispatch(std::string_view method,
                               const base::DictValue& params,
                               RpcReplyCallback* reply,
                               RpcErrorCallback* fail) {
  using Handler = void (ContextRegistry::*)(const base::DictValue&,
                                            RpcReplyCallback, RpcErrorCallback);
  static constexpr std::pair<std::string_view, Handler> kHandlers[] = {
      {"contexts.open", &ContextRegistry::Open},
      {"contexts.close", &ContextRegistry::Close},
      {"contexts.flush", &ContextRegistry::Flush},
      {"contexts.compact", &ContextRegistry::Compact},
      {"contexts.digest", &ContextRegistry::Digest},
  };
  for (const auto& [name, handler] : kHandlers) {
    if (method == name) {
      (this->*handler)(params, std::move(*reply), std::move(*fail));
      return true;
    }
  }
  return false;
}

void ContextRegistry::Digest(const base::DictValue& params,
                             RpcReplyCallback reply,
                             RpcErrorCallback fail) {
  const std::string* id = params.FindString("profile");
  OpenContext* ctx = id ? Find(*id) : nullptr;
  if (!ctx) {
    std::move(fail).Run("not_found", "unknown context");
    return;
  }
  ComputeContinuityDigest(*ctx, std::move(reply), std::move(fail));
}

void ContextRegistry::Open(const base::DictValue& params,
                           RpcReplyCallback reply,
                           RpcErrorCallback fail) {
  base::expected<OpenRequest, OpenProblem> parsed = ParseOpenRequest(params);
  if (!parsed.has_value()) {
    std::move(fail).Run(parsed.error().kind, parsed.error().message);
    return;
  }
  OpenRequest request = std::move(parsed.value());
  if (Find(request.profile_id)) {
    std::move(fail).Run("conflict", "the context is already open");
    return;
  }
  if (request.direct_network) {
    emit_event_.Run("host.warning",
                    base::DictValue()
                        .Set("category", "network")
                        .Set("message",
                             "development host without a gateway: the "
                             "context uses the direct network")
                        .Set("profile", request.profile_id));
  }
  const base::FilePath profile_path = request.profile_path;
  if (contexts_.empty()) {
    ApplyToHost(request);
  }
  model::SetModelForPath(profile_path, std::move(request.model));
  profile::DeliverHostDataKey(request.data_key);
  profile::RegisterProfileDataKey(profile_path, request.data_key);
  profile::RegisterExternalProfile(profile_path, request.restore_session);
  g_browser_process->profile_manager()->CreateProfileAsync(
      profile_path,
      base::BindOnce(&ContextRegistry::OnProfileLoaded,
                     weak_factory_.GetWeakPtr(), std::move(request),
                     std::move(reply), std::move(fail)));
}

void ContextRegistry::OnProfileLoaded(OpenRequest request,
                                      RpcReplyCallback reply,
                                      RpcErrorCallback fail,
                                      Profile* loaded) {
  if (!loaded) {
    profile::UnregisterExternalProfile(request.profile_path);
    profile::UnregisterProfileDataKey(request.profile_path);
    model::ClearModelForPath(request.profile_path);
    std::move(fail).Run("internal_error", "failed to load profile");
    return;
  }
  RestoreChromeDefaults(*loaded->GetPrefs());
  loaded->GetPrefs()->SetFilePath(prefs::kDownloadDefaultDirectory,
                                  request.downloads);
  // ungoogled-chromium's own default differs from Chrome's: the model decides.
  loaded->GetPrefs()->SetString(prefs::kWebRTCIPHandlingPolicy,
                                request.webrtc_policy);
  if (!request.accept_languages.empty()) {
    loaded->GetPrefs()->SetString(language::prefs::kAcceptLanguages,
                                  request.accept_languages);
  }
  SessionStartupPref::SetStartupPref(
      loaded, SessionStartupPref(request.restore_session
                                     ? SessionStartupPref::LAST
                                     : SessionStartupPref::DEFAULT));
  auto ctx = std::make_unique<OpenContext>();
  ctx->profile_id = request.profile_id;
  ctx->profile_path = request.profile_path;
  ctx->profile = loaded;
  ctx->keep_alive = std::make_unique<ScopedProfileKeepAlive>(
      loaded, ProfileKeepAliveOrigin::kBackgroundMode);
  ctx->catalog_refs = std::move(request.catalog_refs);
  ctx->restore_session = request.restore_session;
  OpenContext& ref = *ctx;
  contexts_[request.profile_id] = std::move(ctx);
  ref.events = std::make_unique<PageEvents>(*this, ref);
  ref.downloads = std::make_unique<ContextDownloads>(*this, ref);
  PrepareContext(ref, std::move(request), std::move(reply), std::move(fail));
}

void ContextRegistry::LaunchContextTabs(
    OpenContext& ctx,
    const std::vector<std::string>& start_urls) {
  StartupTabs tabs;
  for (const std::string& raw : start_urls) {
    if (GURL url(raw); url.is_valid()) {
      tabs.emplace_back(url);
    }
  }
  BrowserWindowInterface* window = nullptr;
  if (ctx.restore_session) {
    window = SessionRestore::RestoreSession(
        ctx.profile, nullptr,
        SessionRestore::SYNCHRONOUS | SessionRestore::RESTORE_BROWSER |
            SessionRestore::ALWAYS_CREATE_TABBED_BROWSER,
        tabs);
  } else {
    window = EnsureContextWindow(ctx);
    for (bool first = true; const StartupTab& tab : tabs) {
      chrome::AddTabAt(window, tab.url, -1, std::exchange(first, false));
    }
  }
  if (window && window->GetTabStripModel()->empty()) {
    chrome::AddTabAt(window, GURL("about:blank"), -1, true);
  }
  if (window && window->GetWindow()) {
    window->GetWindow()->Show();
  }
}

std::string ContextRegistry::EnsurePageId(OpenContext& ctx,
                                          content::WebContents* contents) {
  for (const auto& [id, ptr] : ctx.pages) {
    if (ptr == contents) {
      return id;
    }
  }
  std::string id = base::StringPrintf("p%d", ctx.next_page_seq++);
  ctx.pages[id] = contents;
  return id;
}

base::DictValue ContextRegistry::BuildPageInfo(OpenContext& ctx,
                                               content::WebContents* contents,
                                               bool active) {
  base::DictValue info;
  info.Set("id", EnsurePageId(ctx, contents));
  info.Set("url", contents->GetVisibleURL().spec());
  info.Set("title", base::UTF16ToUTF8(contents->GetTitle()));
  info.Set("active", active);
  info.Set("loading", contents->IsLoading());
  const content::WebContents* opener =
      contents->GetFirstWebContentsInLiveOriginalOpenerChain();
  for (const auto& [id, page] : ctx.pages) {
    if (opener && page == opener && opener != contents) {
      info.Set("opener", id);
    }
  }
  return info;
}

}  // namespace luzarix::control
