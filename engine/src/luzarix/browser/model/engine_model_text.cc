// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/model/engine_model_text.h"

#include <optional>
#include <string>

namespace luzarix::model {

void ReadTextRendering(const base::DictValue& device, core::DeviceModel& out) {
  const base::DictValue* text = device.FindDict("text_rendering");
  if (!text) {
    return;
  }
  using Model = core::TextRenderingModel;
  Model model;
  const std::string* smoothing = text->FindString("smoothing");
  if (smoothing && *smoothing == "standard") {
    model.smoothing = Model::Smoothing::kStandard;
  } else if (smoothing && *smoothing == "off") {
    model.smoothing = Model::Smoothing::kOff;
  }
  const std::string* structure = text->FindString("pixel_structure");
  if (structure && *structure == "bgr") {
    model.pixel_structure = Model::PixelStructure::kBgr;
  } else if (structure && *structure == "flat") {
    model.pixel_structure = Model::PixelStructure::kFlat;
  }
  if (const base::DictValue* tuned = text->FindDict("tuned")) {
    const std::optional<double> contrast = tuned->FindDouble("contrast");
    const std::optional<double> gamma = tuned->FindDouble("gamma");
    if (contrast && gamma) {
      model.contrast = static_cast<float>(*contrast);
      model.gamma = static_cast<float>(*gamma);
    }
  }
  out.text_rendering = model;
}

}  // namespace luzarix::model
