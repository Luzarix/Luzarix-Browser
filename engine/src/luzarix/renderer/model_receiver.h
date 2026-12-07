// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_RENDERER_MODEL_RECEIVER_H_
#define LUZARIX_RENDERER_MODEL_RECEIVER_H_

#include "content/public/renderer/render_thread_observer.h"
#include "luzarix/common/mojom/device_model.mojom.h"
#include "mojo/public/cpp/bindings/associated_receiver_set.h"
#include "mojo/public/cpp/bindings/pending_associated_receiver.h"

namespace luzarix::renderer {

// Receives the device model on the renderer's main thread, over the IPC
// channel, ahead of every frame and worker, and hands it to the fingerprint
// surfaces.
class ModelReceiver : public content::RenderThreadObserver,
                      public mojom::RendererModel {
 public:
  ModelReceiver();
  ModelReceiver(const ModelReceiver&) = delete;
  ModelReceiver& operator=(const ModelReceiver&) = delete;
  ~ModelReceiver() override;

  // content::RenderThreadObserver:
  void RegisterMojoInterfaces(
      blink::AssociatedInterfaceRegistry* associated_interfaces) override;
  void UnregisterMojoInterfaces(
      blink::AssociatedInterfaceRegistry* associated_interfaces) override;

 private:
  void Bind(mojo::PendingAssociatedReceiver<mojom::RendererModel> receiver);

  // mojom::RendererModel:
  void SetDeviceModel(mojom::DeviceModelPtr model) override;

  mojo::AssociatedReceiverSet<mojom::RendererModel> receivers_;
};

}  // namespace luzarix::renderer

#endif  // LUZARIX_RENDERER_MODEL_RECEIVER_H_
