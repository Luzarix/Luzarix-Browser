// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_RENDERER_WORKER_REQUESTS_RECEIVER_H_
#define LUZARIX_RENDERER_WORKER_REQUESTS_RECEIVER_H_

#include "content/public/renderer/render_thread_observer.h"
#include "luzarix/common/mojom/worker_requests.mojom.h"
#include "mojo/public/cpp/bindings/associated_receiver_set.h"
#include "mojo/public/cpp/bindings/pending_associated_receiver.h"
#include "mojo/public/cpp/bindings/pending_remote.h"

namespace luzarix::renderer {

// Hears over the IPC channel whether the browser wants the requests of this
// process's workers, and passes it to luzarix::worker_requests.
class WorkerRequestsReceiver : public content::RenderThreadObserver,
                               public mojom::WorkerRequests {
 public:
  WorkerRequestsReceiver();
  WorkerRequestsReceiver(const WorkerRequestsReceiver&) = delete;
  WorkerRequestsReceiver& operator=(const WorkerRequestsReceiver&) = delete;
  ~WorkerRequestsReceiver() override;

  // content::RenderThreadObserver:
  void RegisterMojoInterfaces(
      blink::AssociatedInterfaceRegistry* associated_interfaces) override;
  void UnregisterMojoInterfaces(
      blink::AssociatedInterfaceRegistry* associated_interfaces) override;

 private:
  void Bind(mojo::PendingAssociatedReceiver<mojom::WorkerRequests> receiver);

  // mojom::WorkerRequests:
  void SetLog(mojo::PendingRemote<mojom::WorkerRequestLog> log) override;

  mojo::AssociatedReceiverSet<mojom::WorkerRequests> receivers_;
};

}  // namespace luzarix::renderer

#endif  // LUZARIX_RENDERER_WORKER_REQUESTS_RECEIVER_H_
