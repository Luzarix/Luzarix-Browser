// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_CORE_DEVICE_MODEL_H_
#define LUZARIX_CORE_DEVICE_MODEL_H_

#include <array>
#include <cstdint>
#include <optional>
#include <string>
#include <string_view>
#include <vector>

#include "luzarix/core/audio/audio_output.h"
#include "luzarix/core/gpu/gpu_set.h"
#include "luzarix/core/keyboard/keyboard_layout.h"
#include "luzarix/core/media/media_devices.h"
#include "luzarix/core/speech/voices.h"

namespace luzarix::core {

// Plain structs of the device section of a profile (lbp/1). The engine fills
// them from the lbc/1 model of a context; every surface is computed from them.

enum class OsName { kWindows, kMacOs };

enum class CpuArch { kX86_64, kArm64 };

struct OsModel {
  OsName name = OsName::kWindows;
  // Marketing version: "10" or "11" for Windows, the major version for macOS.
  std::string version;
  // Windows build number ("26100") or the full macOS version ("15.5.0").
  std::string build;
  CpuArch arch = CpuArch::kX86_64;
  int bitness = 64;
};

// The colour gamut of a display (the `color-gamut` media feature).
enum class ColorGamut { kSrgb, kP3, kRec2020 };

struct ScreenModel {
  int width = 0;
  int height = 0;
  int left = 0;
  int top = 0;
  int avail_width = 0;
  int avail_height = 0;
  // Offsets of the available area from |left| / |top|.
  int avail_left = 0;
  int avail_top = 0;
  double dpr = 1.0;
  int color_depth = 24;
  int refresh_hz = 60;
  ColorGamut gamut = ColorGamut::kSrgb;
  // High dynamic range (`dynamic-range: high`).
  bool hdr = false;
  // The built-in display of a laptop (Window Management API `isInternal`).
  bool internal = false;
};

// The browser window (lbp/1 device.window): outer size and position in CSS
// pixels of the virtual desktop.
struct WindowModel {
  int width = 0;
  int height = 0;
  int x = 0;
  int y = 0;
  bool maximized = false;
};

// Colour scheme and accessibility preferences (lbp/1 device.theme): the
// `prefers-*`, `forced-colors` and `inverted-colors` media features.
struct ThemeModel {
  enum class Contrast { kNoPreference, kMore, kLess };
  bool dark = false;
  bool reduced_motion = false;
  Contrast contrast = Contrast::kNoPreference;
  bool forced_colors = false;
  bool inverted_colors = false;
};

// What a page reads of the GPU set (the catalogue document of device.gpu).
struct GpuModel {
  // UNMASKED_VENDOR_WEBGL: "Google Inc. (NVIDIA)".
  std::string unmasked_vendor;
  // UNMASKED_RENDERER_WEBGL: the ANGLE string of the OS.
  std::string unmasked_renderer;
  // Dedicated video memory in MiB; 0 when the set names none. No page reads
  // it: it decides whether Chrome offers its on-device model.
  int vram_mb = 0;
  // The set's WebGL 1 and WebGL 2 views; absent while the set arrives
  // unexpanded (then WebGL stays Chrome's own apart from the strings).
  std::optional<WebGlView> webgl;
  std::optional<WebGlView> webgl2;
  // The set's WebGPU adapter; absent when the set has none.
  std::optional<WebGpuView> webgpu;
  // The set is expanded and names no WebGPU adapter: the claimed system has
  // none, and requestAdapter() resolves null.
  bool no_webgpu_adapter = false;
};

// The position the Geolocation API reports (lbp/1 coordinates in effect).
struct GeoModel {
  double latitude = 0;
  double longitude = 0;
  double accuracy_m = 0;
};

// A laptop's battery as getBattery() reports it (lbp/1 battery present).
struct BatteryModel {
  int level_percent = 100;
  bool charging = true;
};

// How the system draws text (lbp/1 device.text_rendering, ADR 0010): font
// smoothing and, where the ClearType tuner ran, DirectWrite's enhanced contrast
// and gamma. Chrome reads them into every text raster, canvas included.
struct TextRenderingModel {
  enum class Smoothing { kClearType, kStandard, kOff };
  enum class PixelStructure { kRgb, kBgr, kFlat };
  Smoothing smoothing = Smoothing::kClearType;
  PixelStructure pixel_structure = PixelStructure::kRgb;
  // The tuner's values; nullopt: never tuned (Skia's defaults).
  std::optional<float> contrast;
  std::optional<float> gamma;
};

// What the user set in the graphics driver's control panel for every program
// (lbp/1 device.graphics_driver, ADR 0012).
struct GraphicsDriverModel {
  // The anisotropic filtering the driver forces (2, 4, 8, 16); 0:
  // application-controlled, the driver's default.
  int anisotropic_filtering = 0;
};

struct DeviceModel {
  OsModel os;
  // Chromium version of the engine ("158.0.8127.107"): the claimed version.
  std::string engine_version;
  int cpu_cores = 0;
  int memory_gb = 0;
  // Size of the disk the storage quota is a share of; 0 when the model names
  // none.
  int storage_gb = 0;
  std::vector<ScreenModel> screens;
  // Absent: the browser places its window on the model's screen itself.
  std::optional<WindowModel> window;
  ThemeModel theme;
  // Absent: text drawn as the host draws it.
  std::optional<TextRenderingModel> text_rendering;
  // The keyboard's name ("de-DE"), and what its keys type (browser process
  // only; absent for a layout the catalogue does not know: the US one).
  std::string keyboard_layout;
  std::optional<KeyboardLayout> keyboard_keys;
  int touch_points = 0;
  // Absent for a device without a battery (a desktop).
  std::optional<BatteryModel> battery;
  // IANA time zone in effect ("Europe/Berlin", "UTC").
  std::string timezone;
  // Languages in effect, the default first ("de-DE", "de", "en-US", "en").
  std::vector<std::string> languages;
  // Absent when geolocation is blocked.
  std::optional<GeoModel> geolocation;
  GpuModel gpu;
  GraphicsDriverModel graphics_driver;
  // Installed font families (row 12): the model's font set and the user's own
  // fonts; empty when the model names none (the host's fonts stay).
  std::vector<std::string> fonts;
  // speechSynthesis.getVoices() (row 14): the model's voice set in its order;
  // empty when the model names none (the host's voices stay).
  std::vector<VoiceModel> voices;
  AudioModel audio;
  // enumerateDevices() (row 15); absent when the model names no counts (the
  // host's devices stay).
  std::optional<MediaDevicesModel> media_devices;
  // The profile's salt (lbp/1 noise.seed, core/seed/seed.h): places the
  // profile's renderers on the host's cores and draws the on-device model's
  // download. Browser process only: a renderer's copy is all zeros.
  std::array<uint8_t, 32> seed = {};
  // Surfaces left native for diagnostics (names of docs/reference/surfaces.md).
  std::vector<std::string> disabled_surfaces;
};

// What the keys of |model|'s keyboard type.
const KeyboardLayout& LayoutOf(const DeviceModel& model);

// navigator.deviceMemory for |memory_gb| of installed memory: rounded to the
// nearest power of two, then limited to [2, 32], as Chrome 158 does on
// desktops (third_party/blink/common/device_memory).
double NavigatorDeviceMemory(int memory_gb);

// navigator.hardwareConcurrency: the model's logical cores, at least 1.
int NavigatorHardwareConcurrency(const DeviceModel& model);

// Major version of the engine ("158" of "158.0.8127.107"); 0 when malformed.
int EngineMajorVersion(const DeviceModel& model);

// The anisotropic filtering a host of |model| runs with: the driver's, or 0
// when diagnostics left WebGL native.
int HostAnisotropy(const DeviceModel& model);

// Whether |surface| (a name of docs/reference/surfaces.md) follows the model: false
// when diagnostics left it native.
bool SurfaceOn(const DeviceModel& model, std::string_view surface);

}  // namespace luzarix::core

#endif  // LUZARIX_CORE_DEVICE_MODEL_H_
