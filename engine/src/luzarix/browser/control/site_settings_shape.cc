// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/control/site_settings_shape.h"

#include <string_view>

namespace luzarix::control {

namespace {

// Content setting types a site sees as permissions or as remembered state.
constexpr std::string_view kSiteVisibleTypes[] = {
    "ar",
    "automatic_downloads",
    "background_sync",
    "clipboard",
    "client_hints",
    "cookies",
    "durable_storage",
    "file_system_write_guard",
    "geolocation",
    "hid_guard",
    "idle_detection",
    "images",
    "javascript",
    "local_fonts",
    "media_stream_camera",
    "media_stream_mic",
    "midi_sysex",
    "notifications",
    "popups",
    "protocol_handler",
    "sensors",
    "serial_guard",
    "sound",
    "storage_access",
    "top_level_storage_access",
    "usb_guard",
    "vr",
    "window_placement",
};

}  // namespace

base::DictValue SiteSettingsShape(const base::DictValue& exceptions) {
  base::DictValue shape;
  for (const std::string_view type : kSiteVisibleTypes) {
    const base::DictValue* patterns = exceptions.FindDict(type);
    if (!patterns) {
      continue;
    }
    base::DictValue settings;
    for (const auto [pattern, entry] : *patterns) {
      const base::DictValue* fields = entry.GetIfDict();
      const base::Value* setting = fields ? fields->Find("setting") : nullptr;
      if (setting) {
        settings.Set(pattern, setting->Clone());
      }
    }
    if (!settings.empty()) {
      shape.Set(type, std::move(settings));
    }
  }
  return shape;
}

}  // namespace luzarix::control
