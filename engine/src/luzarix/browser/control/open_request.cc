// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/control/open_request.h"

#include <optional>
#include <utility>

#include "base/base64.h"
#include "base/strings/string_util.h"
#include "base/version_info/version_info.h"
#include "chrome/browser/browser_process.h"
#include "chrome/browser/net/system_network_context_manager.h"
#include "luzarix/browser/control/context_network.h"
#include "luzarix/browser/hooks/battery_source.h"
#include "luzarix/browser/hooks/host_disk.h"
#include "luzarix/browser/model/driver_filtering.h"
#include "luzarix/browser/model/engine_model_json.h"
#include "luzarix/browser/model/model_location.h"
#include "luzarix/browser/window/model_screen.h"
#include "luzarix/browser/window/window_mode.h"
#include "third_party/blink/public/common/peerconnection/webrtc_ip_handling_policy.h"

namespace luzarix::control {

namespace {

base::unexpected<OpenProblem> Problem(std::string kind, std::string message) {
  return base::unexpected(OpenProblem{std::move(kind), std::move(message)});
}

base::ListValue CatalogRefs(const base::DictValue& model) {
  base::ListValue out;
  const base::DictValue* device = model.FindDict("device");
  for (const char* field : {"gpu", "fonts", "voices"}) {
    const base::DictValue* ref = device ? device->FindDict(field) : nullptr;
    const std::string* set = ref ? ref->FindString("set") : nullptr;
    const std::optional<int> version =
        ref ? ref->FindInt("version") : std::nullopt;
    if (set && version) {
      out.Append(base::DictValue().Set("set", *set).Set("version", *version));
    }
  }
  return out;
}

std::string WebRtcPolicy(const base::DictValue& model) {
  const std::string* mode = model.FindString("webrtc");
  if (mode && (*mode == "tcp_only" || *mode == "disabled")) {
    return blink::kWebRTCIPHandlingDisableNonProxiedUdp;
  }
  return blink::kWebRTCIPHandlingDefault;
}

std::vector<std::string> StartUrls(const base::DictValue& settings) {
  std::vector<std::string> urls;
  if (const base::ListValue* list = settings.FindList("urls")) {
    for (const base::Value& item : *list) {
      if (item.is_string()) {
        urls.push_back(item.GetString());
      }
    }
  }
  return urls;
}

}  // namespace

OpenRequest::OpenRequest() = default;
OpenRequest::~OpenRequest() = default;
OpenRequest::OpenRequest(OpenRequest&&) = default;
OpenRequest& OpenRequest::operator=(OpenRequest&&) = default;

base::expected<OpenRequest, OpenProblem> ParseOpenRequest(
    const base::DictValue& params) {
  const std::string* profile_id = params.FindString("profile");
  const base::DictValue* model = params.FindDict("model");
  const std::string* key = params.FindString("data_key");
  const std::string* user_data =
      params.FindStringByDottedPath("paths.user_data");
  const std::string* downloads =
      params.FindStringByDottedPath("paths.downloads");
  const base::DictValue* settings = params.FindDict("settings");
  if (!profile_id || !model || !key || !user_data || !downloads || !settings) {
    return Problem("invalid_params", "missing contexts.open fields");
  }
  const std::optional<std::vector<uint8_t>> key_bytes =
      base::Base64Decode(*key);
  if (!key_bytes || key_bytes->size() != 32) {
    return Problem("invalid_params", "data_key must be 32 bytes");
  }
  std::string network_problem;
  const NetworkFit fit =
      CheckContextNetwork(params.FindDict("network"), &network_problem);
  if (fit == NetworkFit::kRefused) {
    return Problem("not_supported", network_problem);
  }
  std::string model_problem;
  std::optional<core::DeviceModel> parsed = model::ParseEngineModel(
      *model, version_info::GetVersionNumber(), model_problem);
  if (!parsed) {
    return Problem("invalid_params", "bad model: " + model_problem);
  }
  if (!model::HostFiltersLike(*parsed)) {
    return Problem("not_supported",
                   "the host was started with another anisotropic filtering");
  }
  OpenRequest request;
  request.profile_id = *profile_id;
  request.model = std::move(*parsed);
  base::span(request.data_key).copy_from(base::span(*key_bytes).first<32>());
  request.profile_path =
      base::FilePath::FromUTF8Unsafe(*user_data).AppendASCII("Default");
  request.downloads = base::FilePath::FromUTF8Unsafe(*downloads);
  request.restore_session =
      settings->FindBool("restore_session").value_or(true);
  request.start_urls = StartUrls(*settings);
  request.extensions = profile_extensions::ParseExtensionSettings(*settings);
  request.catalog_refs = CatalogRefs(*model);
  request.webrtc_policy = WebRtcPolicy(*model);
  request.quic = model->FindBool("quic").value_or(true);
  request.accept_languages = base::JoinString(request.model.languages, ",");
  request.direct_network = fit == NetworkFit::kDevelopmentDirect;
  return request;
}

void ApplyToHost(const OpenRequest& request) {
  // A visible host has monitors of its own: with the surface switched off its
  // pages see those.
  if (window::IsOffscreen() || core::SurfaceOn(request.model, "screen")) {
    window::ApplyModelScreens(request.model.screens);
  }
  model::SetHostPosition(request.model.geolocation);
  if (!request.quic) {
    g_browser_process->system_network_context_manager()->DisableQuic();
  }
  hooks::SetHostDiskBytes(
      request.model.storage_gb > 0
          ? std::optional<int64_t>(int64_t{request.model.storage_gb} << 30)
          : std::nullopt);
  if (request.model.battery) {
    hooks::SetHostBattery(
        hooks::BatteryValues{request.model.battery->charging,
                             request.model.battery->level_percent / 100.0});
  }
}

}  // namespace luzarix::control
