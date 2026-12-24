// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_CONTROL_WORKER_REQUESTS_H_
#define LUZARIX_BROWSER_CONTROL_WORKER_REQUESTS_H_

#include "base/functional/callback.h"
#include "base/memory/raw_ptr.h"
#include "content/public/browser/render_process_host_creation_observer.h"
#include "luzarix/common/mojom/worker_requests.mojom.h"
#include "mojo/public/cpp/bindings/pending_remote.h"
#include "mojo/public/cpp/bindings/receiver_set.h"
#include "third_party/blink/public/mojom/loader/resource_load_info.mojom-forward.h"
#include "url/gurl.h"

namespace content {
class BrowserContext;
class RenderProcessHost;
}  // namespace content

namespace luzarix::control {

// Hears of the requests of a context's workers which no page is told of, from
// all its renderer processes, as long as it lives. Without it the processes
// report nothing.
class WorkerRequests : public mojom::WorkerRequestLog,
                       public content::RenderProcessHostCreationObserver {
 public:
  using Listener =
      base::RepeatingCallback<void(mojom::WorkerKind kind,
                                   const GURL& worker,
                                   const blink::mojom::ResourceLoadInfo& load)>;

  WorkerRequests(content::BrowserContext* context, Listener listener);
  WorkerRequests(const WorkerRequests&) = delete;
  WorkerRequests& operator=(const WorkerRequests&) = delete;
  ~WorkerRequests() override;

  // content::RenderProcessHostCreationObserver:
  void OnRenderProcessHostCreated(content::RenderProcessHost* host) override;

 private:
  // Gives every process of the context a log of its own, or none.
  void TellProcesses(bool logged);
  mojo::PendingRemote<mojom::WorkerRequestLog> NewLog();
  void Tell(content::RenderProcessHost& host,
            mojo::PendingRemote<mojom::WorkerRequestLog> log);

  // mojom::WorkerRequestLog:
  void OnRequestDone(mojom::WorkerKind kind,
                     const GURL& worker,
                     blink::mojom::ResourceLoadInfoPtr load) override;

  const raw_ptr<content::BrowserContext> context_;
  const Listener listener_;
  mojo::ReceiverSet<mojom::WorkerRequestLog> receivers_;
};

}  // namespace luzarix::control

#endif  // LUZARIX_BROWSER_CONTROL_WORKER_REQUESTS_H_
