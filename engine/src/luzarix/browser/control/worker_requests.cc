// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/control/worker_requests.h"

#include <utility>

#include "content/public/browser/render_process_host.h"
#include "ipc/ipc_channel_proxy.h"
#include "mojo/public/cpp/bindings/associated_remote.h"
#include "third_party/blink/public/mojom/loader/resource_load_info.mojom.h"

namespace luzarix::control {

WorkerRequests::WorkerRequests(content::BrowserContext* context,
                               Listener listener)
    : context_(context), listener_(std::move(listener)) {
  TellProcesses(true);
}

WorkerRequests::~WorkerRequests() {
  TellProcesses(false);
}

void WorkerRequests::OnRenderProcessHostCreated(
    content::RenderProcessHost* host) {
  if (host->GetBrowserContext() == context_) {
    Tell(*host, NewLog());
  }
}

void WorkerRequests::TellProcesses(bool logged) {
  for (auto it = content::RenderProcessHost::AllHostsIterator(); !it.IsAtEnd();
       it.Advance()) {
    content::RenderProcessHost* host = it.GetCurrentValue();
    if (host->GetBrowserContext() == context_ &&
        host->IsInitializedAndNotDead()) {
      Tell(*host, logged ? NewLog() : mojo::NullRemote());
    }
  }
}

mojo::PendingRemote<mojom::WorkerRequestLog> WorkerRequests::NewLog() {
  mojo::PendingRemote<mojom::WorkerRequestLog> log;
  receivers_.Add(this, log.InitWithNewPipeAndPassReceiver());
  return log;
}

void WorkerRequests::Tell(content::RenderProcessHost& host,
                          mojo::PendingRemote<mojom::WorkerRequestLog> log) {
  if (IPC::ChannelProxy* channel = host.GetChannel()) {
    mojo::AssociatedRemote<mojom::WorkerRequests> process;
    channel->GetRemoteAssociatedInterface(&process);
    process->SetLog(std::move(log));
  }
}

void WorkerRequests::OnRequestDone(mojom::WorkerKind kind,
                                   const GURL& worker,
                                   blink::mojom::ResourceLoadInfoPtr load) {
  listener_.Run(kind, worker, *load);
}

}  // namespace luzarix::control
