// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/control/page_marks.h"

#include <algorithm>
#include <array>
#include <cstddef>

#include "base/strings/utf_string_conversions.h"
#include "third_party/skia/include/core/SkColor.h"
#include "ui/gfx/canvas.h"
#include "ui/gfx/font_list.h"
#include "ui/gfx/geometry/rect_conversions.h"
#include "ui/gfx/geometry/rect_f.h"
#include "ui/gfx/geometry/size.h"
#include "ui/gfx/image/image_skia.h"

namespace luzarix::control {

namespace {

// Neighbours differ, and white text is readable on each.
constexpr auto kColours = std::to_array<SkColor>({
    SkColorSetRGB(0xC6, 0x28, 0x28),
    SkColorSetRGB(0x15, 0x65, 0xC0),
    SkColorSetRGB(0x2E, 0x7D, 0x32),
    SkColorSetRGB(0x6A, 0x1B, 0x9A),
    SkColorSetRGB(0xAD, 0x57, 0x00),
    SkColorSetRGB(0x00, 0x69, 0x5C),
});
constexpr int kLabelPadding = 2;

void DrawFrame(gfx::Canvas& canvas, const gfx::Rect& box, SkColor colour) {
  gfx::RectF frame(box);
  canvas.DrawRect(frame, colour);
  frame.Inset(1);
  if (!frame.IsEmpty()) {
    canvas.DrawRect(frame, colour);
  }
}

void DrawLabel(gfx::Canvas& canvas,
               const gfx::Size& picture,
               const PageMark& mark,
               const gfx::FontList& font,
               SkColor colour) {
  const std::u16string text = base::UTF8ToUTF16(mark.label);
  const gfx::Size size(
      gfx::Canvas::GetStringWidth(text, font) + 2 * kLabelPadding,
      font.GetHeight());
  const int right = std::max(0, picture.width() - size.width());
  const int above = mark.box.y() - size.height();
  const gfx::Rect place(gfx::Point(std::clamp(mark.box.x(), 0, right),
                                   above >= 0 ? above : mark.box.y()),
                        size);
  canvas.FillRect(place, colour);
  canvas.DrawStringRectWithFlags(text, font, SK_ColorWHITE, place,
                                 gfx::Canvas::TEXT_ALIGN_CENTER);
}

}  // namespace

std::vector<PageMark> MarksOf(const base::ListValue& list) {
  std::vector<PageMark> marks;
  for (const base::Value& item : list) {
    const base::DictValue* mark = item.GetIfDict();
    const std::string* label = mark ? mark->FindString("label") : nullptr;
    const base::DictValue* box = mark ? mark->FindDict("box") : nullptr;
    if (!label || !box) {
      continue;
    }
    const auto side = [&](const char* name) {
      return static_cast<float>(box->FindDouble(name).value_or(0));
    };
    marks.push_back(
        {*label, gfx::ToEnclosingRect(gfx::RectF(
                     side("x"), side("y"), side("width"), side("height")))});
  }
  return marks;
}

SkBitmap WithMarks(const SkBitmap& picture,
                   const std::vector<PageMark>& marks) {
  const gfx::Size size(picture.width(), picture.height());
  gfx::Canvas canvas(size, /*image_scale=*/1.0f, /*is_opaque=*/true);
  canvas.DrawImageInt(gfx::ImageSkia::CreateFrom1xBitmap(picture), 0, 0);
  const gfx::FontList font;
  for (size_t at = 0; at < marks.size(); ++at) {
    DrawFrame(canvas, marks[at].box, kColours[at % kColours.size()]);
  }
  // Over every frame, so that none hides a label.
  for (size_t at = 0; at < marks.size(); ++at) {
    DrawLabel(canvas, size, marks[at], font, kColours[at % kColours.size()]);
  }
  return canvas.GetBitmap();
}

}  // namespace luzarix::control
