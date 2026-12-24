// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_CONTROL_CONTEXT_DOWNLOADS_H_
#define LUZARIX_BROWSER_CONTROL_CONTEXT_DOWNLOADS_H_

#include <map>
#include <string>
#include <vector>

#include "base/files/file_path.h"
#include "base/memory/raw_ref.h"
#include "base/memory/weak_ptr.h"
#include "base/time/time.h"
#include "base/values.h"
#include "components/download/content/public/all_download_item_notifier.h"

namespace download {
class DownloadItem;
}

namespace luzarix::control {

class ContextRegistry;
struct OpenContext;

// The downloads of one context: reports them as lba/1 `download.started`,
// `download.progress` (at most once a second each) and `download.finished`.
// In an offscreen window nobody can answer Chrome's "Keep" question about a
// file type or an insecure address: such files are kept (never opened).
class ContextDownloads : public download::AllDownloadItemNotifier::Observer {
 public:
  ContextDownloads(ContextRegistry& registry, OpenContext& ctx);
  ContextDownloads(const ContextDownloads&) = delete;
  ContextDownloads& operator=(const ContextDownloads&) = delete;
  ~ContextDownloads() override;

  // `DownloadInfo` of each download, newest first.
  base::ListValue List() const;
  // Saves new downloads into |folder| without asking.
  void SetFolder(const base::FilePath& folder);
  // False when no download in progress has |id|.
  bool Cancel(const std::string& id);

 private:
  struct Followed {
    bool started = false;
    base::TimeTicks told;
  };

  // download::AllDownloadItemNotifier::Observer:
  void OnDownloadCreated(content::DownloadManager* manager,
                         download::DownloadItem* item) override;
  void OnDownloadUpdated(content::DownloadManager* manager,
                         download::DownloadItem* item) override;
  void OnDownloadRemoved(content::DownloadManager* manager,
                         download::DownloadItem* item) override;

  void Keep(const std::string& id);
  void Tell(const std::string& event, const download::DownloadItem& item);
  void TellProgress(const download::DownloadItem& item, Followed& followed);
  base::DictValue Info(const download::DownloadItem& item) const;
  std::vector<download::DownloadItem*> Items() const;

  const raw_ref<ContextRegistry> registry_;
  const raw_ref<OpenContext> ctx_;
  // Downloads in progress, by id.
  std::map<std::string, Followed> followed_;
  download::AllDownloadItemNotifier notifier_;
  base::WeakPtrFactory<ContextDownloads> weak_factory_{this};
};

}  // namespace luzarix::control

#endif  // LUZARIX_BROWSER_CONTROL_CONTEXT_DOWNLOADS_H_
