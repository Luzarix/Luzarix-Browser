// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/renderer/worker_requests/worker_requests.h"

#include <atomic>
#include <utility>

#include "base/functional/bind.h"
#include "base/no_destructor.h"
#include "base/synchronization/lock.h"
#include "base/task/thread_pool.h"
#include "base/thread_annotations.h"
#include "mojo/public/cpp/bindings/shared_remote.h"
#include "third_party/blink/public/mojom/loader/resource_load_info.mojom.h"
#include "url/url_constants.h"

namespace luzarix::worker_requests {

namespace {

using SharedLog = mojo::SharedRemote<mojom::WorkerRequestLog>;

constinit std::atomic<bool> g_logged{false};

class LogHolder {
 public:
  void Set(SharedLog log) {
    base::AutoLock hold(lock_);
    log_ = std::move(log);
  }

  SharedLog Get() {
    base::AutoLock hold(lock_);
    return log_;
  }

 private:
  base::Lock lock_;
  SharedLog log_ GUARDED_BY(lock_);
};

LogHolder& Holder() {
  static base::NoDestructor<LogHolder> holder;
  return *holder;
}

// The address of a `data:` worker is its whole script: only the scheme is told.
GURL AddressOf(const GURL& script) {
  return script.SchemeIs(url::kDataScheme) ? GURL("data:") : script;
}

void OnLoaded(mojom::WorkerKind kind,
              const GURL& script,
              bool frame_is_told,
              blink::mojom::ResourceLoadInfo& load) {
  const GURL worker = AddressOf(script.is_empty() ? load.original_url : script);
  if (frame_is_told) {
    load.luzarix_worker = worker;
    return;
  }
  if (const SharedLog log = Holder().Get()) {
    log->OnRequestDone(kind, worker, load.Clone());
  }
}

}  // namespace

void SetLog(mojo::PendingRemote<mojom::WorkerRequestLog> log) {
  const bool logged = log.is_valid();
  SharedLog shared;
  if (logged) {
    // Not the main thread: a busy page would hold back what workers report.
    shared.Bind(std::move(log), base::ThreadPool::CreateSequencedTaskRunner({}));
  }
  Holder().Set(std::move(shared));
  g_logged.store(logged, std::memory_order_release);
}

bool AreLogged() {
  return g_logged.load(std::memory_order_acquire);
}

LoadObserver ObserverOf(mojom::WorkerKind kind, GURL script) {
  return base::BindOnce(&OnLoaded, kind, std::move(script));
}

}  // namespace luzarix::worker_requests
