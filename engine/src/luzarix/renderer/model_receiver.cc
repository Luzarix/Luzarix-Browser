// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/renderer/model_receiver.h"

#include <optional>
#include <utility>

#include "base/functional/bind.h"
#include "base/logging.h"
#include "luzarix/common/device_model_mojom.h"
#include "luzarix/renderer/fingerprint/identity/heap_limit.h"
#include "luzarix/renderer/fingerprint/process_model.h"
#include "third_party/blink/public/common/associated_interfaces/associated_interface_registry.h"
#include "v8/include/v8-isolate.h"

namespace luzarix::renderer {

ModelReceiver::ModelReceiver() = default;

ModelReceiver::~ModelReceiver() = default;

void ModelReceiver::RegisterMojoInterfaces(
    blink::AssociatedInterfaceRegistry* associated_interfaces) {
  associated_interfaces->AddInterface<mojom::RendererModel>(
      base::BindRepeating(&ModelReceiver::Bind, base::Unretained(this)));
}

void ModelReceiver::UnregisterMojoInterfaces(
    blink::AssociatedInterfaceRegistry* associated_interfaces) {
  associated_interfaces->RemoveInterface(mojom::RendererModel::Name_);
}

void ModelReceiver::Bind(
    mojo::PendingAssociatedReceiver<mojom::RendererModel> receiver) {
  receivers_.Add(this, std::move(receiver));
}

void ModelReceiver::SetDeviceModel(mojom::DeviceModelPtr model) {
  std::optional<core::DeviceModel> parsed =
      model ? FromMojom(*model) : std::nullopt;
  if (!parsed) {
    receivers_.ReportBadMessage("luzarix: malformed device model");
    return;
  }
  fingerprint::SetProcessModel(std::move(*parsed));
  // The main thread's isolate exists before the model arrives (workers get
  // theirs after it: Blink's hook limits them at their start).
  fingerprint::LimitHeapToModel(v8::Isolate::TryGetCurrent());
}

}  // namespace luzarix::renderer
