// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/model/text_rendering.h"

#include <algorithm>
#include <limits>

#include "build/build_config.h"
#include "luzarix/browser/model/context_models.h"
#include "luzarix/core/device_model.h"
#include "third_party/blink/public/common/renderer_preferences/renderer_preferences.h"
#include "third_party/skia/include/core/SkSurfaceProps.h"
#include "ui/gfx/font_render_params.h"

namespace luzarix::model {

namespace {

using Model = core::TextRenderingModel;

gfx::FontRenderParams::SubpixelRendering SubpixelOf(const Model& text) {
  if (text.smoothing != Model::Smoothing::kClearType) {
    return gfx::FontRenderParams::SUBPIXEL_RENDERING_NONE;
  }
  switch (text.pixel_structure) {
    case Model::PixelStructure::kRgb:
      return gfx::FontRenderParams::SUBPIXEL_RENDERING_RGB;
    case Model::PixelStructure::kBgr:
      return gfx::FontRenderParams::SUBPIXEL_RENDERING_BGR;
    case Model::PixelStructure::kFlat:
      return gfx::FontRenderParams::SUBPIXEL_RENDERING_NONE;
  }
  return gfx::FontRenderParams::SUBPIXEL_RENDERING_NONE;
}

}  // namespace

void ApplyModelTextRendering(content::BrowserContext* context,
                             blink::RendererPreferences& prefs) {
  const core::DeviceModel* model = ModelFor(context);
  if (!model || !model->text_rendering || !core::SurfaceOn(*model, "canvas")) {
    return;
  }
  const Model& text = *model->text_rendering;
  const bool smoothed = text.smoothing != Model::Smoothing::kOff;
  prefs.should_antialias_text = smoothed;
  prefs.use_subpixel_positioning = smoothed;
  prefs.subpixel_rendering = SubpixelOf(text);
#if BUILDFLAG(IS_WIN)
  // As gfx::FontUtilWin clamps DirectWrite's values.
  prefs.text_contrast =
      text.contrast ? std::clamp(*text.contrast,
                                 SkSurfaceProps::kMinContrastInclusive,
                                 SkSurfaceProps::kMaxContrastInclusive)
                    : SK_GAMMA_CONTRAST;
  prefs.text_gamma =
      text.gamma ? std::clamp(*text.gamma, SkSurfaceProps::kMinGammaInclusive,
                              SkSurfaceProps::kMaxGammaExclusive -
                                  std::numeric_limits<float>::epsilon())
                 : SK_GAMMA_EXPONENT;
#endif  // BUILDFLAG(IS_WIN)
}

}  // namespace luzarix::model
