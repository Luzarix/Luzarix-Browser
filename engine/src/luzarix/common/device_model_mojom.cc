// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/common/device_model_mojom.h"

#include <algorithm>
#include <cstdint>
#include <vector>

#include "luzarix/common/gpu_set_mojom.h"

namespace luzarix {

static_assert(static_cast<int>(mojom::ColorGamut::kP3) ==
                  static_cast<int>(core::ColorGamut::kP3) &&
              static_cast<int>(mojom::ColorGamut::kRec2020) ==
                  static_cast<int>(core::ColorGamut::kRec2020));

mojom::DeviceModelPtr ToMojom(const core::DeviceModel& model) {
  auto result = mojom::DeviceModel::New();
  result->engine_version = model.engine_version;
  result->cpu_cores = model.cpu_cores;
  result->memory_gb = model.memory_gb;
  result->timezone = model.timezone;
  result->languages = model.languages;
  result->keyboard_layout = model.keyboard_layout;
  result->touch_points = model.touch_points;
  for (const core::ScreenModel& screen : model.screens) {
    result->screens.push_back(mojom::ScreenModel::New(
        static_cast<mojom::ColorGamut>(screen.gamut), screen.hdr,
        screen.color_depth));
  }
  result->gpu = GpuToMojom(model.gpu);
  result->audio = mojom::AudioModel::New(model.audio.sample_rate,
                                         model.audio.max_channel_count,
                                         model.audio.buffer_frames);
  result->noise = mojom::NoiseModel::New(
      std::vector<uint8_t>(model.noise.seed.begin(), model.noise.seed.end()),
      model.noise.canvas, model.noise.webgl, model.noise.audio,
      model.noise.client_rects);
  result->disabled_surfaces = model.disabled_surfaces;
  return result;
}

std::optional<core::DeviceModel> FromMojom(const mojom::DeviceModel& model) {
  if (!model.gpu || !model.audio || !model.noise ||
      model.noise->seed.size() != core::NoiseModel().seed.size()) {
    return std::nullopt;
  }
  core::DeviceModel result;
  result.engine_version = model.engine_version;
  result.cpu_cores = model.cpu_cores;
  result.memory_gb = model.memory_gb;
  result.timezone = model.timezone;
  result.languages = model.languages;
  result.keyboard_layout = model.keyboard_layout;
  result.touch_points = model.touch_points;
  for (const mojom::ScreenModelPtr& screen : model.screens) {
    if (!screen) {
      return std::nullopt;
    }
    core::ScreenModel& out = result.screens.emplace_back();
    out.gamut = static_cast<core::ColorGamut>(screen->gamut);
    out.hdr = screen->hdr;
    out.color_depth = screen->color_depth;
  }
  result.gpu = GpuFromMojom(*model.gpu);
  result.audio = {model.audio->sample_rate, model.audio->max_channel_count,
                  model.audio->buffer_frames};
  std::ranges::copy(model.noise->seed, result.noise.seed.begin());
  result.noise.canvas = model.noise->canvas;
  result.noise.webgl = model.noise->webgl;
  result.noise.audio = model.noise->audio;
  result.noise.client_rects = model.noise->client_rects;
  result.disabled_surfaces = model.disabled_surfaces;
  return result;
}

}  // namespace luzarix
