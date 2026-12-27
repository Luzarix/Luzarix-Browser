// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/startup.h"

#include <optional>

#include "luzarix/browser/control/clipboard_handlers.h"
#include "luzarix/browser/control/control_endpoint.h"
#include "luzarix/browser/control/network_rules.h"
#include "luzarix/browser/dev/dev_driver.h"
#include "luzarix/browser/hooks/device_memory_source.h"
#include "luzarix/browser/hooks/extension_hardware.h"
#include "luzarix/browser/hooks/keyboard_layout_source.h"
#include "luzarix/browser/hooks/location_source.h"
#include "luzarix/browser/hooks/on_device_model.h"
#include "luzarix/browser/hooks/protected_video.h"
#include "luzarix/browser/hooks/renderer_preferences_source.h"
#include "luzarix/browser/hooks/speech_voice_source.h"
#include "luzarix/browser/hooks/update_request.h"
#include "luzarix/browser/hooks/user_agent_source.h"
#include "luzarix/browser/hooks/web_preferences_source.h"
#include "luzarix/browser/hooks/window_source.h"
#include "luzarix/browser/hooks/worker_sockets.h"
#include "luzarix/browser/input/layout_map.h"
#include "luzarix/browser/model/context_models.h"
#include "luzarix/browser/model/language_detection_model.h"
#include "luzarix/browser/model/model_location.h"
#include "luzarix/browser/model/model_voices.h"
#include "luzarix/browser/model/on_device_model.h"
#include "luzarix/browser/model/page_preferences.h"
#include "luzarix/browser/model/renderer_delivery.h"
#include "luzarix/browser/model/text_rendering.h"
#include "luzarix/browser/model/user_agent.h"
#include "luzarix/browser/profile/profile_context_options.h"
#include "luzarix/browser/protected_video/claimed_computer.h"

namespace luzarix {

namespace {

// navigator.keyboard.getLayoutMap() of a context's model (row 22).
std::optional<hooks::KeyboardLayoutMap> KeyboardLayoutOfContext(
    content::BrowserContext* context) {
  const core::DeviceModel* model = model::ModelFor(context);
  if (!model || model->keyboard_layout.empty() ||
      !core::SurfaceOn(*model, "keyboard")) {
    return std::nullopt;
  }
  return input::ModelLayoutMap(core::LayoutOf(*model));
}

}  // namespace

void OnBrowserProcessStarting() {
  control::TakeControlEnvironment();
  control::SetUpHostClipboard();
  model::LoadHostModel();
  hooks::SetUserAgentSource(&model::UserAgentOfContext);
  hooks::SetDeviceMemorySource(&model::DeviceMemoryOfContext);
  hooks::SetExtensionHardwareSource(&model::ExtensionHardwareOfContext);
  hooks::SetUpdateModelSource(&model::ModelFor);
  hooks::SetKeyboardLayoutSource(&KeyboardLayoutOfContext);
  hooks::SetLocationProviderSource(&model::MakeModelLocationProvider);
  if (control::IsControlledHost()) {
    profile::ServeContextsOnly();
    model::AllowSystemLocation();
  }
  hooks::SetWebPreferencesSource(&model::ApplyModelWebPreferences);
  hooks::SetRendererPreferencesSource(&model::ApplyModelTextRendering);
  hooks::SetModelWindowSource(&model::ModelWindowOfContext);
  hooks::SetWorkerSocketSource(&control::RulesOfWorkerSocket);
  hooks::SetSpeechVoiceSource({&model::SendModelVoices, &model::ToHostVoice});
  hooks::SetOnDeviceModelSource(
      {&model::OnDeviceModelOfContext, &model::DownloadModelOfContext});
  hooks::SetProtectedVideoSource({&protected_video::OfferAsClaimedComputer,
                                  &protected_video::MakeStandInKeys});
  model::UseLanguageDetectionModel();
}

void OnBrowserStarted() {
  control::StartControlEndpoint();
  dev::StartDevDriverIfAsked();
}

bool StorageServiceInBrowserProcess() {
  return control::IsControlledHost();
}

void OnRenderProcessWillLaunch(content::RenderProcessHost* host) {
  model::DeliverToRenderer(host);
}

}  // namespace luzarix
