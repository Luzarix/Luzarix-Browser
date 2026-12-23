// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/model/engine_model_sets.h"

#include <string>

#include "luzarix/browser/model/keyboard_layout_json.h"

namespace luzarix::model {

namespace {

// The font families of the model, in its order.
void ReadFonts(const base::ListValue* fonts, core::DeviceModel& out) {
  if (!fonts) {
    return;
  }
  for (const base::Value& family : *fonts) {
    if (const std::string* name = family.GetIfString()) {
      out.fonts.push_back(*name);
    }
  }
}

// The voice set: the catalogue document of device.voices, whose "voices"
// list is speechSynthesis.getVoices() of that OS and language.
void ReadVoices(const base::DictValue* document, core::DeviceModel& out) {
  const base::ListValue* voices =
      document ? document->FindList("voices") : nullptr;
  if (!voices) {
    return;
  }
  for (const base::Value& entry : *voices) {
    const base::DictValue* voice = entry.GetIfDict();
    const std::string* name = voice ? voice->FindString("name") : nullptr;
    const std::string* lang = voice ? voice->FindString("lang") : nullptr;
    if (name && lang) {
      out.voices.push_back(core::VoiceModel{
          *name, *lang, voice->FindBool("local_service").value_or(true),
          voice->FindBool("default").value_or(false)});
    }
  }
}

// device.media_devices: how many devices of each kind.
void ReadMediaDevices(const base::DictValue* devices, core::DeviceModel& out) {
  if (!devices) {
    return;
  }
  out.media_devices =
      core::MediaDevicesModel{devices->FindInt("cameras").value_or(1),
                              devices->FindInt("microphones").value_or(1),
                              devices->FindInt("speakers").value_or(1)};
}

}  // namespace

void ReadCatalogueSets(const base::DictValue& model, core::DeviceModel& out) {
  ReadFonts(model.FindList("fonts"), out);
  ReadVoices(model.FindDict("voices"), out);
  ReadMediaDevices(model.FindDictByDottedPath("device.media_devices"), out);
  out.keyboard_keys = ReadKeyboardLayout(model.FindDict("keyboard_keys"));
}

}  // namespace luzarix::model
