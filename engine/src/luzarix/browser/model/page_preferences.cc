// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/model/page_preferences.h"

#include "luzarix/browser/model/context_models.h"
#include "luzarix/core/screen/input_class.h"
#include "third_party/blink/public/common/web_preferences/web_preferences.h"
#include "third_party/blink/public/mojom/css/preferred_color_scheme.mojom-shared.h"
#include "third_party/blink/public/mojom/css/preferred_contrast.mojom-shared.h"
#include "third_party/blink/public/mojom/webpreferences/web_preferences.mojom-shared.h"

namespace luzarix::model {

namespace {

using blink::mojom::HoverType;
using blink::mojom::PointerType;
using blink::mojom::PreferredColorScheme;
using blink::mojom::PreferredContrast;

static_assert(static_cast<int>(PointerType::kPointerNone) ==
                  core::kPointerNone &&
              static_cast<int>(PointerType::kPointerCoarseType) ==
                  core::kPointerCoarse &&
              static_cast<int>(PointerType::kPointerFineType) ==
                  core::kPointerFine);
static_assert(static_cast<int>(HoverType::kHoverNone) == core::kHoverNone &&
              static_cast<int>(HoverType::kHoverHoverType) ==
                  core::kHoverHover);

void ApplyInputClass(const core::DeviceModel& model,
                     blink::web_pref::WebPreferences& prefs) {
  const core::InputClass input = core::InputClassOf(model.touch_points);
  prefs.pointer_events_max_touch_points = input.max_touch_points;
  prefs.available_pointer_types = input.pointer_types;
  prefs.available_hover_types = input.hover_types;
  prefs.primary_pointer_type = static_cast<PointerType>(input.primary_pointer);
  prefs.primary_hover_type = static_cast<HoverType>(input.primary_hover);
}

PreferredContrast ContrastOf(core::ThemeModel::Contrast contrast) {
  switch (contrast) {
    case core::ThemeModel::Contrast::kMore:
      return PreferredContrast::kMore;
    case core::ThemeModel::Contrast::kLess:
      return PreferredContrast::kLess;
    case core::ThemeModel::Contrast::kNoPreference:
      return PreferredContrast::kNoPreference;
  }
  return PreferredContrast::kNoPreference;
}

void ApplyTheme(const core::ThemeModel& theme,
                blink::web_pref::WebPreferences& prefs) {
  const PreferredColorScheme scheme =
      theme.dark ? PreferredColorScheme::kDark : PreferredColorScheme::kLight;
  prefs.preferred_color_scheme = scheme;
  // Chrome's default theme follows the colour mode, and so does the root
  // scrollbar.
  prefs.preferred_root_scrollbar_color_scheme = scheme;
  prefs.preferred_contrast = ContrastOf(theme.contrast);
  prefs.prefers_reduced_motion = theme.reduced_motion;
  prefs.prefers_reduced_transparency = false;
  prefs.in_forced_colors = theme.forced_colors;
  prefs.is_forced_colors_disabled = false;
  prefs.inverted_colors = theme.inverted_colors;
}

}  // namespace

void ApplyModelWebPreferences(content::BrowserContext* context,
                              blink::web_pref::WebPreferences& prefs) {
  const core::DeviceModel* model = ModelFor(context);
  if (!model) {
    return;
  }
  // Google Chrome carries its API key and offers translation by default, so
  // its pages have the translate service (HTMLAnchorElement.hrefTranslate);
  // the keyless ungoogled-chromium build has none (row 36).
  prefs.translate_service_available = true;
  if (core::SurfaceOn(*model, "touch")) {
    ApplyInputClass(*model, prefs);
  }
  if (core::SurfaceOn(*model, "media_queries")) {
    ApplyTheme(model->theme, prefs);
  }
}

std::optional<hooks::ModelWindow> ModelWindowOfContext(
    content::BrowserContext* context) {
  const core::DeviceModel* model = ModelFor(context);
  if (!model || !model->window || model->window->width <= 0 ||
      model->window->height <= 0 || model->screens.empty() ||
      !core::SurfaceOn(*model, "screen")) {
    return std::nullopt;
  }
  const core::WindowModel& window = *model->window;
  const core::ScreenModel& screen = model->screens.front();
  return hooks::ModelWindow{
      .bounds = gfx::Rect(window.x, window.y, window.width, window.height),
      .maximized = window.maximized,
      .screen = gfx::Size(screen.width, screen.height),
      .available = gfx::Size(
          screen.avail_width > 0 ? screen.avail_width : screen.width,
          screen.avail_height > 0 ? screen.avail_height : screen.height)};
}

}  // namespace luzarix::model
