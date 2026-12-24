// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/control/context_downloads.h"

#include <algorithm>
#include <utility>

#include "base/functional/bind.h"
#include "base/task/sequenced_task_runner.h"
#include "chrome/browser/download/download_prefs.h"
#include "chrome/browser/profiles/profile.h"
#include "chrome/common/pref_names.h"
#include "components/download/public/common/download_item.h"
#include "components/prefs/pref_service.h"
#include "content/public/browser/download_item_utils.h"
#include "content/public/browser/download_manager.h"
#include "luzarix/browser/control/context_registry.h"
#include "luzarix/browser/window/window_mode.h"
#include "url/gurl.h"

namespace luzarix::control {

namespace {

using download::DownloadItem;

constexpr base::TimeDelta kProgressInterval = base::Seconds(1);

std::string StateName(const DownloadItem& item) {
  switch (item.GetState()) {
    case DownloadItem::IN_PROGRESS:
      return "in_progress";
    case DownloadItem::COMPLETE:
      return "completed";
    case DownloadItem::CANCELLED:
      return "cancelled";
    case DownloadItem::INTERRUPTED:
    case DownloadItem::MAX_DOWNLOAD_STATE:
      return "failed";
  }
}

// base::Value has no 64-bit integers; the channel writes whole doubles as
// integers.
double Bytes(int64_t count) {
  return static_cast<double>(std::max<int64_t>(count, 0));
}

void SetSizes(base::DictValue& value, const DownloadItem& item) {
  value.Set("received_bytes", Bytes(item.GetReceivedBytes()));
  if (item.GetTotalBytes() > 0) {
    value.Set("total_bytes", Bytes(item.GetTotalBytes()));
  }
}

}  // namespace

ContextDownloads::ContextDownloads(ContextRegistry& registry, OpenContext& ctx)
    : registry_(registry),
      ctx_(ctx),
      notifier_(ctx.profile->GetDownloadManager(), this) {}

ContextDownloads::~ContextDownloads() = default;

base::ListValue ContextDownloads::List() const {
  std::vector<DownloadItem*> items = Items();
  std::ranges::stable_sort(items, std::ranges::greater(),
                           &DownloadItem::GetStartTime);
  base::ListValue list;
  for (const DownloadItem* item : items) {
    list.Append(Info(*item));
  }
  return list;
}

void ContextDownloads::SetFolder(const base::FilePath& folder) {
  DownloadPrefs* prefs = DownloadPrefs::FromBrowserContext(ctx_->profile);
  prefs->SetDownloadPath(folder);
  prefs->SetSaveFilePath(folder);
  ctx_->profile->GetPrefs()->SetBoolean(prefs::kPromptForDownload, false);
}

bool ContextDownloads::Cancel(const std::string& id) {
  for (DownloadItem* item : Items()) {
    if (item->GetGuid() == id && !item->IsDone()) {
      item->Cancel(/*user_cancel=*/true);
      return true;
    }
  }
  return false;
}

void ContextDownloads::OnDownloadCreated(content::DownloadManager* manager,
                                         DownloadItem* item) {
  OnDownloadUpdated(manager, item);
}

// Downloads of earlier sessions come from the history already ended: they are
// listed but never reported.
void ContextDownloads::OnDownloadUpdated(content::DownloadManager* manager,
                                         DownloadItem* item) {
  if (item->IsTransient()) {
    return;
  }
  const std::string& id = item->GetGuid();
  if (item->GetState() != DownloadItem::IN_PROGRESS) {
    if (followed_.erase(id) > 0) {
      Tell("download.finished", *item);
    }
    return;
  }
  Followed& followed = followed_[id];
  // The file's name is known a little after the download began.
  if (item->GetTargetFilePath().empty()) {
    return;
  }
  if (!followed.started) {
    followed.started = true;
    followed.told = base::TimeTicks::Now();
    Tell("download.started", *item);
  } else {
    TellProgress(*item, followed);
  }
  if (window::IsOffscreen() && (item->IsDangerous() || item->IsInsecure())) {
    base::SequencedTaskRunner::GetCurrentDefault()->PostTask(
        FROM_HERE, base::BindOnce(&ContextDownloads::Keep,
                                  weak_factory_.GetWeakPtr(), id));
  }
}

void ContextDownloads::OnDownloadRemoved(content::DownloadManager* manager,
                                         DownloadItem* item) {
  followed_.erase(item->GetGuid());
}

void ContextDownloads::Keep(const std::string& id) {
  const auto find = [this, &id]() -> DownloadItem* {
    content::DownloadManager* manager = notifier_.GetManager();
    DownloadItem* item = manager ? manager->GetDownloadByGuid(id) : nullptr;
    return item && !item->IsDone() ? item : nullptr;
  };
  if (DownloadItem* item = find(); item && item->IsInsecure()) {
    item->ValidateInsecureDownload();
  }
  if (DownloadItem* item = find(); item && item->IsDangerous()) {
    item->ValidateDangerousDownload();
  }
}

void ContextDownloads::Tell(const std::string& event,
                            const DownloadItem& item) {
  registry_->emitter().Run(event, base::DictValue()
                                      .Set("profile", ctx_->profile_id)
                                      .Set("download", Info(item)));
}

void ContextDownloads::TellProgress(const DownloadItem& item,
                                    Followed& followed) {
  const base::TimeTicks now = base::TimeTicks::Now();
  if (now - followed.told < kProgressInterval) {
    return;
  }
  followed.told = now;
  base::DictValue progress;
  progress.Set("profile", ctx_->profile_id);
  progress.Set("id", item.GetGuid());
  SetSizes(progress, item);
  registry_->emitter().Run("download.progress", std::move(progress));
}

base::DictValue ContextDownloads::Info(const DownloadItem& item) const {
  base::FilePath path = item.GetTargetFilePath();
  if (path.empty()) {
    path = DownloadPrefs::FromBrowserContext(ctx_->profile)
               ->DownloadPath()
               .Append(item.GetFileNameToReportUser());
  }
  base::DictValue info;
  info.Set("id", item.GetGuid());
  info.Set("url", item.GetURL().spec());
  info.Set("path", path.AsUTF8Unsafe());
  info.Set("state", StateName(item));
  SetSizes(info, item);
  const content::WebContents* page =
      content::DownloadItemUtils::GetWebContents(&item);
  for (const auto& [id, contents] : ctx_->pages) {
    if (page && contents == page) {
      info.Set("page", id);
    }
  }
  return info;
}

std::vector<DownloadItem*> ContextDownloads::Items() const {
  content::DownloadManager::DownloadVector all;
  if (content::DownloadManager* manager = notifier_.GetManager()) {
    manager->GetAllDownloads(&all);
  }
  std::vector<DownloadItem*> items;
  for (DownloadItem* item : all) {
    if (!item->IsTransient()) {
      items.push_back(item);
    }
  }
  return items;
}

}  // namespace luzarix::control
