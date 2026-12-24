// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/model/context_models.h"

#include <atomic>
#include <map>
#include <memory>
#include <optional>
#include <string>
#include <utility>
#include <vector>

#include "base/environment.h"
#include "base/json/json_reader.h"
#include "base/logging.h"
#include "base/no_destructor.h"
#include "base/synchronization/lock.h"
#include "base/version_info/version_info.h"
#include "content/public/browser/browser_context.h"
#include "luzarix/browser/model/driver_filtering.h"
#include "luzarix/browser/model/engine_model_json.h"

namespace luzarix::model {

namespace {

constexpr char kModelVariable[] = "LUZARIX_DEVICE_MODEL";

constinit std::atomic<const core::DeviceModel*> g_host_model{nullptr};

struct ContextModelTable {
  base::Lock lock;
  // Owned for the lifetime of the host so pointers read on any thread stay
  // valid even after a context closes.
  std::vector<std::unique_ptr<const core::DeviceModel>> arena;
  std::map<base::FilePath, const core::DeviceModel*> by_path;
};

ContextModelTable& Table() {
  static base::NoDestructor<ContextModelTable> table;
  return *table;
}

base::FilePath CanonicalPath(const base::FilePath& path) {
  return path.NormalizePathSeparators().StripTrailingSeparators();
}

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
  SetHostFiltering(*parsed);
  g_host_model.store(new core::DeviceModel(std::move(*parsed)),
                     std::memory_order_release);
}

void SetModelForPath(const base::FilePath& profile_path,
                     core::DeviceModel model) {
  ContextModelTable& table = Table();
  base::AutoLock guard(table.lock);
  auto owned = std::make_unique<const core::DeviceModel>(std::move(model));
  const core::DeviceModel* ptr = owned.get();
  table.arena.push_back(std::move(owned));
  table.by_path[CanonicalPath(profile_path)] = ptr;
}

void ClearModelForPath(const base::FilePath& profile_path) {
  ContextModelTable& table = Table();
  base::AutoLock guard(table.lock);
  table.by_path.erase(CanonicalPath(profile_path));
}

const core::DeviceModel* ModelFor(content::BrowserContext* context) {
  if (context) {
    ContextModelTable& table = Table();
    base::AutoLock guard(table.lock);
    const auto found = table.by_path.find(CanonicalPath(context->GetPath()));
    if (found != table.by_path.end()) {
      return found->second;
    }
  }
  return g_host_model.load(std::memory_order_acquire);
}

std::optional<float> DeviceMemoryOfContext(content::BrowserContext* context) {
  const core::DeviceModel* model = ModelFor(context);
  if (!model || model->memory_gb <= 0 || !core::SurfaceOn(*model, "hardware")) {
    return std::nullopt;
  }
  return static_cast<float>(core::NavigatorDeviceMemory(model->memory_gb));
}

hooks::ExtensionHardware ExtensionHardwareOfContext(
    content::BrowserContext* context) {
  const core::DeviceModel* model = ModelFor(context);
  if (!model || !core::SurfaceOn(*model, "hardware")) {
    return {};
  }
  return {.cpu_cores = model->cpu_cores, .memory_gb = model->memory_gb};
}

}  // namespace luzarix::model
