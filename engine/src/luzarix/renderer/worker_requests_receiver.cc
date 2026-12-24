// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/renderer/worker_requests_receiver.h"

#include <utility>

#include "base/functional/bind.h"
#include "luzarix/renderer/worker_requests/worker_requests.h"
#include "third_party/blink/public/common/associated_interfaces/associated_interface_registry.h"

namespace luzarix::renderer {

WorkerRequestsReceiver::WorkerRequestsReceiver() = default;

WorkerRequestsReceiver::~WorkerRequestsReceiver() = default;

void WorkerRequestsReceiver::RegisterMojoInterfaces(
    blink::AssociatedInterfaceRegistry* associated_interfaces) {
  associated_interfaces->AddInterface<mojom::WorkerRequests>(
      base::BindRepeating(&WorkerRequestsReceiver::Bind,
                          base::Unretained(this)));
}

void WorkerRequestsReceiver::UnregisterMojoInterfaces(
    blink::AssociatedInterfaceRegistry* associated_interfaces) {
  associated_interfaces->RemoveInterface(mojom::WorkerRequests::Name_);
}

void WorkerRequestsReceiver::Bind(
    mojo::PendingAssociatedReceiver<mojom::WorkerRequests> receiver) {
  receivers_.Add(this, std::move(receiver));
}

void WorkerRequestsReceiver::SetLog(
    mojo::PendingRemote<mojom::WorkerRequestLog> log) {
  worker_requests::SetLog(std::move(log));
}

}  // namespace luzarix::renderer
