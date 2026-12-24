// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/control/context_registry.h"

#include <algorithm>
#include <climits>
#include <cstdint>
#include <utility>
#include <vector>

#include "base/barrier_closure.h"
#include "base/files/file_util.h"
#include "base/task/thread_pool.h"
#include "chrome/browser/profiles/keep_alive/scoped_profile_keep_alive.h"
#include "chrome/browser/profiles/profile.h"
#include "chrome/browser/sessions/exit_type_service.h"
#include "chrome/browser/sessions/session_service.h"
#include "chrome/browser/sessions/session_service_factory.h"
#include "chrome/browser/ui/browser_window/public/browser_window_interface.h"
#include "chrome/browser/ui/browser_window/public/profile_browser_collection.h"
#include "components/prefs/pref_service.h"
#include "content/public/browser/storage_partition.h"
#include "luzarix/browser/control/cdp_connections.h"
#include "luzarix/browser/control/closed_windows.h"
#include "luzarix/browser/control/worker_requests.h"
#include "luzarix/browser/model/context_models.h"
#include "luzarix/browser/profile/profile_context_options.h"
#include "services/network/public/mojom/cookie_manager.mojom.h"
#include "ui/base/base_window.h"

namespace luzarix::control {

namespace {

int ClampJsonBytes(int64_t size) {
  return static_cast<int>(std::clamp<int64_t>(size, 0, INT_MAX));
}

void CloseProfileBrowsers(Profile* profile) {
  ProfileBrowserCollection* collection =
      ProfileBrowserCollection::GetForProfile(profile);
  if (!collection) {
    return;
  }
  std::vector<BrowserWindowInterface*> windows;
  collection->ForEach([&](BrowserWindowInterface* browser) {
    windows.push_back(browser);
    return true;
  });
  for (BrowserWindowInterface* browser : windows) {
    if (browser && browser->GetWindow()) {
      browser->GetWindow()->Close();
    }
  }
}

// With no window open (the user closed the last one), Chrome keeps that
// window as a pending close so the next start restores it: the session is
// not rebuilt from the (absent) windows then.
void FreezeSessionForStop(Profile* profile) {
  if (SessionService* ss =
          SessionServiceFactory::GetForProfileIfExisting(profile);
      ss && HasOpenWindows(profile)) {
    ss->ResetFromCurrentBrowsers();
  }
  if (auto* exit_svc = ExitTypeService::GetInstanceForProfile(profile)) {
    exit_svc->SetCurrentSessionExitType(ExitType::kClean);
  }
  SessionServiceFactory::ShutdownForProfile(profile);
}

}  // namespace

void ContextRegistry::FlushProfileState(Profile* profile,
                                        base::OnceClosure done) {
  if (SessionService* ss =
          SessionServiceFactory::GetForProfileIfExisting(profile);
      ss && HasOpenWindows(profile)) {
    ss->ResetFromCurrentBrowsers();
  }
  content::StoragePartition* partition = profile->GetDefaultStoragePartition();
  partition->Flush();
  auto barrier = base::BarrierClosure(2, std::move(done));
  partition->GetCookieManagerForBrowserProcess()->FlushCookieStore(barrier);
  profile->GetPrefs()->CommitPendingWrite(barrier);
}

void ContextRegistry::Flush(const base::DictValue& params,
                            RpcReplyCallback reply,
                            RpcErrorCallback fail) {
  const std::string* id = params.FindString("profile");
  OpenContext* ctx = id ? Find(*id) : nullptr;
  if (!ctx) {
    std::move(fail).Run("not_found", "unknown context");
    return;
  }
  FlushProfileState(
      ctx->profile,
      base::BindOnce([](RpcReplyCallback cb) { std::move(cb).Run({}); },
                     std::move(reply)));
}

void ContextRegistry::Close(const base::DictValue& params,
                            RpcReplyCallback reply,
                            RpcErrorCallback fail) {
  const std::string* id = params.FindString("profile");
  const auto it = id ? contexts_.find(*id) : contexts_.end();
  if (it == contexts_.end()) {
    std::move(fail).Run("not_found", "unknown context");
    return;
  }
  std::unique_ptr<OpenContext> ctx = std::move(it->second);
  contexts_.erase(it);
  ctx->cdp.clear();
  ctx->worker_requests.reset();
  Profile* loaded = ctx->profile;
  FreezeSessionForStop(loaded);
  const bool flush = params.FindBool("flush").value_or(true);
  auto finish = base::BindOnce(
      [](std::unique_ptr<OpenContext> closing, RpcReplyCallback cb) {
        CloseProfileBrowsers(closing->profile);
        profile::UnregisterExternalProfile(closing->profile_path);
        model::ClearModelForPath(closing->profile_path);
        closing->keep_alive.reset();
        std::move(cb).Run({});
      },
      std::move(ctx), std::move(reply));
  if (flush) {
    FlushProfileState(loaded, std::move(finish));
  } else {
    std::move(finish).Run();
  }
}

void ContextRegistry::Compact(const base::DictValue& params,
                              RpcReplyCallback reply,
                              RpcErrorCallback fail) {
  const std::string* id = params.FindString("profile");
  OpenContext* ctx = id ? Find(*id) : nullptr;
  if (!ctx) {
    std::move(fail).Run("not_found", "unknown context");
    return;
  }
  const base::FilePath path = ctx->profile_path;
  FlushProfileState(
      ctx->profile,
      base::BindOnce(
          [](base::FilePath folder, RpcReplyCallback cb) {
            base::ThreadPool::PostTaskAndReplyWithResult(
                FROM_HERE, {base::MayBlock()},
                base::BindOnce(&base::ComputeDirectorySize, folder),
                base::BindOnce(
                    [](RpcReplyCallback out, int64_t size) {
                      const int clamped = ClampJsonBytes(size);
                      std::move(out).Run(base::DictValue()
                                             .Set("before_bytes", clamped)
                                             .Set("after_bytes", clamped));
                    },
                    std::move(cb)));
          },
          path, std::move(reply)));
}

void ContextRegistry::OnLastWindowClosed(Profile* profile) {
  if (shutting_down_) {
    return;
  }
  for (const auto& [id, ctx] : contexts_) {
    if (ctx->profile == profile) {
      // lbc/1 `host.windows_closed`: the service stops the profile.
      emit_event_.Run("host.windows_closed",
                      base::DictValue().Set("profile", id));
      return;
    }
  }
}

void ContextRegistry::PrepareShutdown(base::OnceClosure done) {
  shutting_down_ = true;
  if (contexts_.empty()) {
    std::move(done).Run();
    return;
  }
  auto barrier = base::BarrierClosure(contexts_.size(), std::move(done));
  for (auto& [_, ctx] : contexts_) {
    ctx->cdp.clear();
    ctx->worker_requests.reset();
    FreezeSessionForStop(ctx->profile);
    FlushProfileState(ctx->profile, barrier);
  }
}

}  // namespace luzarix::control
