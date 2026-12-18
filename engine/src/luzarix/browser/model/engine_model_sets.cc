// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/model/engine_model_sets.h"

#include <string>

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
      out.voices.push_back(
          core::VoiceModel{*name, *lang,
                           voice->FindBool("local_service").value_or(true),
                           voice->FindBool("default").value_or(false)});
    }
  }
}

}  // namespace

void ReadCatalogueSets(const base::DictValue& model, core::DeviceModel& out) {
  ReadFonts(model.FindList("fonts"), out);
  ReadVoices(model.FindDict("voices"), out);
}

}  // namespace luzarix::model
