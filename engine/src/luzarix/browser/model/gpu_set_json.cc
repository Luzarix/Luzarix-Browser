// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/model/gpu_set_json.h"

#include <algorithm>
#include <cmath>
#include <optional>
#include <string>
#include <utility>
#include <vector>

#include "luzarix/core/gpu/webgl_parameters.h"

namespace luzarix::model {

namespace {

std::vector<std::string> Strings(const base::ListValue* list) {
  std::vector<std::string> result;
  if (list) {
    for (const base::Value& item : *list) {
      if (const std::string* text = item.GetIfString()) {
        result.push_back(*text);
      }
    }
  }
  return result;
}

// One number, or the numbers of a list; empty when anything is not a number.
std::vector<double> Numbers(const base::Value& value) {
  if (std::optional<double> number = value.GetIfDouble()) {
    return {*number};
  }
  std::vector<double> result;
  if (const base::ListValue* list = value.GetIfList()) {
    for (const base::Value& item : *list) {
      const std::optional<double> number = item.GetIfDouble();
      if (!number) {
        return {};
      }
      result.push_back(*number);
    }
  }
  return result;
}

void ReadParameters(const base::DictValue* parameters, core::WebGlView& out) {
  if (!parameters) {
    return;
  }
  for (const auto [name, value] : *parameters) {
    const core::WebGlParameterInfo* info = core::FindWebGlParameter(name);
    std::vector<double> numbers = Numbers(value);
    if (info && numbers.size() == static_cast<size_t>(info->count)) {
      out.parameters.push_back({info->pname, std::move(numbers)});
    }
  }
}

void ReadPrecisions(const base::DictValue* precisions, core::WebGlView& out) {
  if (!precisions) {
    return;
  }
  for (const auto [key, value] : *precisions) {
    core::ShaderPrecision precision;
    const std::vector<double> numbers = Numbers(value);
    if (numbers.size() != 3 ||
        !core::ShaderPrecisionKey(key, precision.shader_type,
                                  precision.precision_type)) {
      continue;
    }
    precision.range_min = static_cast<int>(numbers[0]);
    precision.range_max = static_cast<int>(numbers[1]);
    precision.precision = static_cast<int>(numbers[2]);
    out.shader_precisions.push_back(precision);
  }
}

std::optional<core::WebGlView> ReadWebGl(const base::DictValue* view) {
  if (!view) {
    return std::nullopt;
  }
  core::WebGlView result;
  ReadParameters(view->FindDict("parameters"), result);
  result.extensions = Strings(view->FindList("extensions"));
  ReadPrecisions(view->FindDict("shader_precision"), result);
  return result;
}

std::string StringOf(const base::DictValue& dict, std::string_view key) {
  const std::string* value = dict.FindString(key);
  return value ? *value : std::string();
}

std::optional<core::WebGpuView> ReadWebGpu(const base::DictValue* adapter) {
  if (!adapter) {
    return std::nullopt;
  }
  core::WebGpuView result;
  result.vendor = StringOf(*adapter, "vendor");
  result.architecture = StringOf(*adapter, "architecture");
  result.device = StringOf(*adapter, "device");
  result.description = StringOf(*adapter, "description");
  result.features = Strings(adapter->FindList("features"));
  if (const base::DictValue* limits = adapter->FindDict("limits")) {
    for (const auto [name, value] : *limits) {
      const std::optional<double> number = value.GetIfDouble();
      if (number && *number >= 0 && *number <= 0x1p53 &&
          std::floor(*number) == *number) {
        result.limits.push_back({name, static_cast<uint64_t>(*number)});
      }
    }
  }
  return result;
}

}  // namespace

void ReadGpuSet(const base::DictValue& gpu, core::GpuModel& out) {
  out.webgl = ReadWebGl(gpu.FindDict("webgl"));
  out.webgl2 = ReadWebGl(gpu.FindDict("webgl2"));
  out.webgpu = ReadWebGpu(gpu.FindDict("webgpu"));
  out.no_webgpu_adapter = out.webgl.has_value() && !out.webgpu.has_value();
  out.vram_mb = std::max(gpu.FindInt("vram_mb").value_or(0), 0);
}

}  // namespace luzarix::model
