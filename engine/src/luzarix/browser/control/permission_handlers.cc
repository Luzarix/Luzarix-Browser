// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/control/permission_handlers.h"

#include <optional>
#include <string>
#include <utility>
#include <vector>

#include "chrome/browser/content_settings/host_content_settings_map_factory.h"
#include "chrome/browser/permissions/permission_decision_auto_blocker_factory.h"
#include "chrome/browser/profiles/profile.h"
#include "components/content_settings/core/browser/host_content_settings_map.h"
#include "components/content_settings/core/common/content_settings.h"
#include "components/content_settings/core/common/content_settings_pattern.h"
#include "components/content_settings/core/common/content_settings_types.h"
#include "components/permissions/permission_decision_auto_blocker.h"
#include "url/gurl.h"
#include "url/origin.h"

namespace luzarix::control {

namespace {

// The site settings behind a permission of lba/1; empty for an unknown name.
std::vector<ContentSettingsType> SettingsOf(std::string_view name) {
  using enum ContentSettingsType;
  static constexpr std::pair<std::string_view, ContentSettingsType> kTypes[] = {
      {"geolocation", GEOLOCATION},
      {"notifications", NOTIFICATIONS},
      {"camera", MEDIASTREAM_CAMERA},
      {"microphone", MEDIASTREAM_MIC},
      {"clipboard_read", CLIPBOARD_READ_WRITE},
      {"clipboard_write", CLIPBOARD_SANITIZED_WRITE},
      // Chrome asks once for both.
      {"midi", MIDI},
      {"midi", MIDI_SYSEX},
      {"background_sync", BACKGROUND_SYNC},
      {"local_fonts", LOCAL_FONTS},
      {"window_management", WINDOW_MANAGEMENT},
      {"storage_access", STORAGE_ACCESS},
  };
  std::vector<ContentSettingsType> found;
  for (const auto& [known, type] : kTypes) {
    if (known == name) {
      found.push_back(type);
    }
  }
  return found;
}

std::optional<ContentSetting> SettingOf(std::string_view state) {
  if (state == "granted") {
    return CONTENT_SETTING_ALLOW;
  }
  if (state == "denied") {
    return CONTENT_SETTING_BLOCK;
  }
  if (state == "prompt") {
    return CONTENT_SETTING_DEFAULT;
  }
  return std::nullopt;
}

void Write(HostContentSettingsMap& map,
           const GURL& site,
           ContentSettingsType type,
           ContentSetting setting) {
  if (type != ContentSettingsType::STORAGE_ACCESS) {
    map.SetContentSettingDefaultScope(site, site, type, setting);
    return;
  }
  // The origin embedded in any site.
  map.SetContentSettingCustomScope(
      ContentSettingsPattern::FromURLNoWildcard(site),
      ContentSettingsPattern::Wildcard(), type, setting);
}

}  // namespace

bool IsPermissionMethod(std::string_view method) {
  return method == "permissions.set";
}

void DispatchPermissionMethod(ContextRegistry& registry,
                              std::string_view method,
                              const base::DictValue& params,
                              RpcReplyCallback reply,
                              RpcErrorCallback fail) {
  const std::string* profile = params.FindString("profile");
  OpenContext* ctx = profile ? registry.Find(*profile) : nullptr;
  if (!ctx) {
    std::move(fail).Run("not_found", "unknown context");
    return;
  }
  const std::string* origin = params.FindString("origin");
  const std::string* name = params.FindString("name");
  const std::string* state = params.FindString("state");
  const GURL site =
      origin ? url::Origin::Create(GURL(*origin)).GetURL() : GURL();
  const std::optional<ContentSetting> setting =
      state ? SettingOf(*state) : std::nullopt;
  const std::vector<ContentSettingsType> types =
      name ? SettingsOf(*name) : std::vector<ContentSettingsType>();
  if (!site.SchemeIsHTTPOrHTTPS() || !setting || types.empty()) {
    std::move(fail).Run("invalid_params",
                        "an http(s) origin, a permission and a state are "
                        "required");
    return;
  }
  HostContentSettingsMap* map =
      HostContentSettingsMapFactory::GetForProfile(ctx->profile);
  permissions::PermissionDecisionAutoBlocker* blocker =
      PermissionDecisionAutoBlockerFactory::GetForProfile(ctx->profile);
  for (const ContentSettingsType type : types) {
    // As Chrome does when the user changes a setting: earlier dismissed
    // prompts no longer count.
    blocker->RemoveEmbargoAndResetCounts(site, type);
    Write(*map, site, type, *setting);
  }
  std::move(reply).Run(base::DictValue());
}

}  // namespace luzarix::control
