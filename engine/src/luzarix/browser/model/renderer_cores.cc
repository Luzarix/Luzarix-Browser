// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/model/renderer_cores.h"

#include <set>

#include "base/no_destructor.h"
#include "content/public/browser/render_process_host.h"
#include "content/public/browser/render_process_host_observer.h"

namespace luzarix::model {

namespace {

// Hosts already watched (UI thread): one binder per host, for all its
// launches.
std::set<content::RenderProcessHost*>& WatchedHosts() {
  static base::NoDestructor<std::set<content::RenderProcessHost*>> hosts;
  return *hosts;
}

// Lives as long as its host: limits each launch of the process once it runs.
class CoreBinder : public content::RenderProcessHostObserver {
 public:
  CoreBinder(content::RenderProcessHost* host, int cores, uint64_t start)
      : cores_(cores), start_(start) {
    host->AddObserver(this);
  }

  void RenderProcessReady(content::RenderProcessHost* host) override {
    LimitProcessCores(host->GetProcess().Handle(), cores_, start_);
  }

  void RenderProcessHostDestroyed(content::RenderProcessHost* host) override {
    WatchedHosts().erase(host);
    host->RemoveObserver(this);
    delete this;
  }

 private:
  ~CoreBinder() override = default;

  const int cores_;
  const uint64_t start_;
};

}  // namespace

void BindRendererCores(content::RenderProcessHost* host,
                       int cores,
                       uint64_t start) {
  if (!host || cores <= 0 || !WatchedHosts().insert(host).second) {
    return;
  }
  new CoreBinder(host, cores, start);
}

}  // namespace luzarix::model
