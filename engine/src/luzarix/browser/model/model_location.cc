// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/model/model_location.h"

#include <memory>
#include <utility>

#include "base/functional/bind.h"
#include "base/memory/weak_ptr.h"
#include "base/no_destructor.h"
#include "base/synchronization/lock.h"
#include "base/task/sequenced_task_runner.h"
#include "base/time/time.h"
#include "build/build_config.h"
#include "services/device/public/cpp/device_features.h"
#include "services/device/public/cpp/geolocation/geolocation_system_permission_manager.h"
#include "services/device/public/cpp/geolocation/location_provider.h"
#include "services/device/public/cpp/geolocation/location_system_permission_status.h"
#include "services/device/public/cpp/geolocation/system_geolocation_source.h"
#include "services/device/public/mojom/geoposition.mojom.h"

namespace luzarix::model {

namespace {

struct HostPosition {
  base::Lock lock;
  bool known = false;
  std::optional<core::GeoModel> position;
};

HostPosition& State() {
  static base::NoDestructor<HostPosition> state;
  return *state;
}

device::mojom::GeopositionResultPtr ResultFor(
    const std::optional<core::GeoModel>& position) {
  if (!position) {
    return device::mojom::GeopositionResult::NewError(
        device::mojom::GeopositionError::New(
            device::mojom::GeopositionErrorCode::kPositionUnavailable,
            "Position unavailable", ""));
  }
  auto fix = device::mojom::Geoposition::New();
  fix->latitude = position->latitude;
  fix->longitude = position->longitude;
  fix->accuracy = position->accuracy_m;
  fix->timestamp = base::Time::Now();
  return device::mojom::GeopositionResult::NewPosition(std::move(fix));
}

class ModelLocationProvider : public device::LocationProvider {
 public:
  explicit ModelLocationProvider(std::optional<core::GeoModel> position)
      : position_(position) {}

  void FillDiagnostics(device::mojom::GeolocationDiagnostics&) override {}

  void SetUpdateCallback(
      const LocationProviderUpdateCallback& callback) override {
    callback_ = callback;
  }

  void StartProvider(bool /*high_accuracy*/) override {
    result_ = ResultFor(position_);
    base::SequencedTaskRunner::GetCurrentDefault()->PostTask(
        FROM_HERE, base::BindOnce(&ModelLocationProvider::Report,
                                  weak_factory_.GetWeakPtr()));
  }

  void StopProvider() override {}

  const device::mojom::GeopositionResult* GetPosition() override {
    return result_.get();
  }

  void OnPermissionGranted() override {}

 private:
  void Report() {
    if (callback_ && result_) {
      callback_.Run(this, result_.Clone());
    }
  }

  std::optional<core::GeoModel> position_;
  LocationProviderUpdateCallback callback_;
  device::mojom::GeopositionResultPtr result_;
  base::WeakPtrFactory<ModelLocationProvider> weak_factory_{this};
};

#if BUILDFLAG(IS_WIN)
class AllowedSystemLocation : public device::SystemGeolocationSource {
 public:
  void RegisterPermissionUpdateCallback(
      PermissionUpdateCallback callback) override {
    callback.Run(device::LocationSystemPermissionStatus::kAllowed);
  }
  void RequestPermission() override {}
};
#endif

}  // namespace

void SetHostPosition(std::optional<core::GeoModel> position) {
  HostPosition& state = State();
  base::AutoLock guard(state.lock);
  if (!state.known) {
    state.known = true;
    state.position = position;
  }
}

std::unique_ptr<device::LocationProvider> MakeModelLocationProvider() {
  HostPosition& state = State();
  base::AutoLock guard(state.lock);
  if (!state.known) {
    return nullptr;
  }
  return std::make_unique<ModelLocationProvider>(state.position);
}

void AllowSystemLocation() {
#if BUILDFLAG(IS_WIN)
  if (features::IsOsLevelGeolocationPermissionSupportEnabled()) {
    device::GeolocationSystemPermissionManager::SetInstance(
        std::make_unique<device::GeolocationSystemPermissionManager>(
            std::make_unique<AllowedSystemLocation>()));
  }
#endif
}

}  // namespace luzarix::model
