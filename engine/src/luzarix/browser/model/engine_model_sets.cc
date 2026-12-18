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

}  // namespace

void ReadCatalogueSets(const base::DictValue& model, core::DeviceModel& out) {
  ReadFonts(model.FindList("fonts"), out);
}

}  // namespace luzarix::model
