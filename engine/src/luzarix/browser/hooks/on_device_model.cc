// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/hooks/on_device_model.h"

#include <atomic>
#include <utility>

namespace luzarix::hooks {

namespace {

constinit std::atomic<decltype(OnDeviceModelSource::availability)>
    g_availability{nullptr};
constinit std::atomic<decltype(OnDeviceModelSource::download)> g_download{
    nullptr};

}  // namespace

void SetOnDeviceModelSource(OnDeviceModelSource source) {
  g_availability.store(source.availability, std::memory_order_release);
  g_download.store(source.download, std::memory_order_release);
}

std::optional<ModelAvailability> OnDeviceModelAvailability(
    content::BrowserContext* context) {
  const auto availability = g_availability.load(std::memory_order_acquire);
  return availability ? availability(context) : std::nullopt;
}

void DownloadOnDeviceModel(content::BrowserContext* context,
                           mojo::ScopedMessagePipeHandle client,
                           mojo::PendingRemote<DownloadObserver> monitor) {
  if (const auto download = g_download.load(std::memory_order_acquire)) {
    download(context, std::move(client), std::move(monitor));
  }
}

}  // namespace luzarix::hooks
