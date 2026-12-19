// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/model/engine_model_json.h"

#include <utility>

#include "luzarix/browser/model/engine_model_sets.h"
#include "luzarix/browser/model/engine_model_text.h"
#include "luzarix/browser/model/gpu_set_json.h"
#include "luzarix/core/noise/seed.h"

namespace luzarix::model {

namespace {

bool ReadOs(const base::DictValue& os, core::OsModel& out) {
  const std::string* name = os.FindString("name");
  const std::string* version = os.FindString("version");
  const std::string* build = os.FindString("build");
  const std::string* arch = os.FindString("arch");
  if (!name || !version || !build || !arch) {
    return false;
  }
  if (*name != "windows" && *name != "macos") {
    return false;
  }
  if (*arch != "x86_64" && *arch != "arm64") {
    return false;
  }
  out.name = *name == "macos" ? core::OsName::kMacOs : core::OsName::kWindows;
  out.version = *version;
  out.build = *build;
  out.arch = *arch == "arm64" ? core::CpuArch::kArm64 : core::CpuArch::kX86_64;
  out.bitness = os.FindInt("bitness").value_or(64);
  return out.bitness == 32 || out.bitness == 64;
}

bool ReadScreen(const base::DictValue& screen, core::ScreenModel& out) {
  const std::optional<int> width = screen.FindInt("width");
  const std::optional<int> height = screen.FindInt("height");
  if (!width || !height) {
    return false;
  }
  out.width = *width;
  out.height = *height;
  out.left = screen.FindInt("left").value_or(0);
  out.top = screen.FindInt("top").value_or(0);
  out.avail_width = screen.FindInt("avail_width").value_or(*width);
  out.avail_height = screen.FindInt("avail_height").value_or(*height);
  out.avail_left = screen.FindInt("avail_left").value_or(0);
  out.avail_top = screen.FindInt("avail_top").value_or(0);
  out.dpr = screen.FindDouble("dpr").value_or(1.0);
  out.color_depth = screen.FindInt("color_depth").value_or(24);
  out.refresh_hz = screen.FindInt("refresh_hz").value_or(60);
  const std::string* gamut = screen.FindString("gamut");
  out.gamut = !gamut || *gamut == "srgb" ? core::ColorGamut::kSrgb
              : *gamut == "p3"           ? core::ColorGamut::kP3
                                         : core::ColorGamut::kRec2020;
  out.hdr = screen.FindBool("hdr").value_or(false);
  out.internal = screen.FindBool("internal").value_or(false);
  return !gamut || *gamut == "srgb" || *gamut == "p3" || *gamut == "rec2020";
}

// The window (absent: the browser places it) and the theme of the device.
void ReadWindowAndTheme(const base::DictValue& device, core::DeviceModel& out) {
  if (const base::DictValue* window = device.FindDict("window")) {
    out.window = core::WindowModel{window->FindInt("width").value_or(0),
                                   window->FindInt("height").value_or(0),
                                   window->FindInt("x").value_or(0),
                                   window->FindInt("y").value_or(0),
                                   window->FindBool("maximized").value_or(false)};
  }
  const base::DictValue* theme = device.FindDict("theme");
  if (!theme) {
    return;
  }
  const std::string* scheme = theme->FindString("color_scheme");
  const std::string* contrast = theme->FindString("contrast");
  out.theme.dark = scheme && *scheme == "dark";
  out.theme.reduced_motion = theme->FindBool("reduced_motion").value_or(false);
  out.theme.contrast =
      !contrast || *contrast == "no-preference"
          ? core::ThemeModel::Contrast::kNoPreference
          : (*contrast == "more" ? core::ThemeModel::Contrast::kMore
                                 : core::ThemeModel::Contrast::kLess);
  out.theme.forced_colors = theme->FindBool("forced_colors").value_or(false);
  out.theme.inverted_colors =
      theme->FindBool("inverted_colors").value_or(false);
}

// The "device" member; false names the bad part in |error|.
bool ReadDevice(const base::DictValue& device,
                core::DeviceModel& out,
                std::string& error) {
  const base::DictValue* os = device.FindDict("os");
  if (!os || !ReadOs(*os, out.os)) {
    error = "device.os";
    return false;
  }
  const std::optional<int> cores = device.FindIntByDottedPath("cpu.cores");
  const std::optional<int> memory = device.FindInt("memory_gb");
  if (!cores || *cores < 1 || !memory || *memory < 1) {
    error = "device.cpu / device.memory_gb";
    return false;
  }
  out.cpu_cores = *cores;
  out.memory_gb = *memory;
  out.storage_gb = device.FindInt("storage_gb").value_or(0);
  out.touch_points = device.FindInt("touch_points").value_or(0);
  const base::DictValue* audio = device.FindDict("audio");
  out.audio.sample_rate =
      (audio ? audio->FindInt("sample_rate") : std::nullopt).value_or(48000);
  out.audio.max_channel_count =
      (audio ? audio->FindInt("max_channel_count") : std::nullopt).value_or(2);
  out.audio.buffer_frames =
      core::AudioBufferFrames(out.os.name == core::OsName::kMacOs);
  if (const base::DictValue* battery = device.FindDict("battery")) {
    out.battery = core::BatteryModel{
        battery->FindInt("level_percent").value_or(100),
        battery->FindBool("charging").value_or(true)};
  }
  if (const base::ListValue* screens = device.FindList("screens")) {
    for (const base::Value& screen : *screens) {
      core::ScreenModel parsed;
      if (!screen.is_dict() || !ReadScreen(screen.GetDict(), parsed)) {
        error = "device.screens";
        return false;
      }
      out.screens.push_back(parsed);
    }
  }
  ReadWindowAndTheme(device, out);
  ReadTextRendering(device, out);
  return true;
}

bool ReadNoise(const base::DictValue& noise, core::NoiseModel& out) {
  const std::string* seed = noise.FindString("seed");
  if (!seed) {
    return false;
  }
  const std::optional<core::Seed> parsed = core::Seed::FromBase64(*seed);
  if (!parsed) {
    return false;
  }
  out.seed = parsed->bytes();
  // Off unless the profile asks (ADR 0010): noise after rendering is detectable.
  out.canvas = noise.FindBool("canvas").value_or(false);
  out.webgl = noise.FindBool("webgl").value_or(false);
  out.audio = noise.FindBool("audio").value_or(false);
  out.client_rects = noise.FindBool("client_rects").value_or(false);
  return true;
}

// The expanded GPU set: its WebGL strings and views when the catalogue
// document carries them (while the service sends only the set's reference,
// WebGL and WebGPU stay Chrome's own).
void ReadGpu(const base::DictValue* gpu, core::GpuModel& out) {
  if (!gpu) {
    return;
  }
  if (const std::string* vendor = gpu->FindString("unmasked_vendor")) {
    out.unmasked_vendor = *vendor;
  }
  if (const std::string* renderer = gpu->FindString("unmasked_renderer")) {
    out.unmasked_renderer = *renderer;
  }
  ReadGpuSet(*gpu, out);
}

// Geolocation (absent when blocked), languages and the surfaces left native.
void ReadOptionalFields(const base::DictValue& model,
                        core::DeviceModel& result) {
  if (const base::DictValue* position = model.FindDict("geolocation")) {
    result.geolocation =
        core::GeoModel{position->FindDouble("latitude").value_or(0),
                       position->FindDouble("longitude").value_or(0),
                       position->FindDouble("accuracy_m").value_or(0)};
  }
  if (const base::ListValue* languages = model.FindList("languages")) {
    for (const base::Value& language : *languages) {
      if (const std::string* tag = language.GetIfString()) {
        result.languages.push_back(*tag);
      }
    }
  }
  if (const base::ListValue* disabled = model.FindList("disabled_surfaces")) {
    for (const base::Value& surface : *disabled) {
      if (const std::string* name = surface.GetIfString()) {
        result.disabled_surfaces.push_back(*name);
      }
    }
  }
}

}  // namespace

std::optional<core::DeviceModel> ParseEngineModel(
    const base::DictValue& model,
    std::string_view engine_version,
    std::string& error) {
  core::DeviceModel result;
  result.engine_version = std::string(engine_version);
  const base::DictValue* device = model.FindDict("device");
  if (!device) {
    error = "device";
    return std::nullopt;
  }
  if (!ReadDevice(*device, result, error)) {
    return std::nullopt;
  }
  const std::string* timezone = model.FindString("timezone");
  const std::string* keyboard = model.FindString("keyboard");
  const base::DictValue* noise = model.FindDict("noise");
  if (!timezone || !keyboard) {
    error = "timezone / keyboard";
    return std::nullopt;
  }
  if (!noise || !ReadNoise(*noise, result.noise)) {
    error = "noise";
    return std::nullopt;
  }
  result.timezone = *timezone;
  result.keyboard_layout = *keyboard;
  ReadGpu(model.FindDict("gpu"), result.gpu);
  ReadOptionalFields(model, result);
  ReadCatalogueSets(model, result);
  return result;
}

}  // namespace luzarix::model
