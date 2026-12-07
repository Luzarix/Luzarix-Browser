// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/model/context_models.h"

#include <atomic>
#include <memory>
#include <optional>
#include <string>

#include "base/environment.h"
#include "base/json/json_reader.h"
#include "base/logging.h"
#include "base/version_info/version_info.h"
#include "luzarix/browser/model/engine_model_json.h"

namespace luzarix::model {

namespace {

constexpr char kModelVariable[] = "LUZARIX_DEVICE_MODEL";

// Set once at start, never freed: read from any thread afterwards.
constinit std::atomic<const core::DeviceModel*> g_host_model{nullptr};

std::optional<std::string> TakeModelVariable() {
#if defined(OFFICIAL_BUILD)
  return std::nullopt;
#else
  std::unique_ptr<base::Environment> environment = base::Environment::Create();
  std::optional<std::string> text = environment->GetVar(kModelVariable);
  if (text) {
    environment->UnSetVar(kModelVariable);
  }
  return text;
#endif
}

}  // namespace

void LoadHostModel() {
  const std::optional<std::string> text = TakeModelVariable();
  if (!text || g_host_model.load(std::memory_order_acquire)) {
    return;
  }
  const std::optional<base::DictValue> json =
      base::JSONReader::ReadDict(*text, base::JSON_PARSE_RFC);
  if (!json) {
    LOG(FATAL) << "luzarix: " << kModelVariable << " is not a JSON object";
  }
  std::string error;
  std::optional<core::DeviceModel> parsed =
      ParseEngineModel(*json, version_info::GetVersionNumber(), error);
  if (!parsed) {
    LOG(FATAL) << "luzarix: the device model is malformed at " << error;
  }
  g_host_model.store(new core::DeviceModel(std::move(*parsed)),
                     std::memory_order_release);
}

const core::DeviceModel* ModelFor(content::BrowserContext* context) {
  return g_host_model.load(std::memory_order_acquire);
}

}  // namespace luzarix::model
