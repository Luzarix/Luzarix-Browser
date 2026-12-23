// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/control/page_image.h"

#include <algorithm>
#include <cstdint>
#include <optional>
#include <string>
#include <utility>
#include <vector>

#include "base/files/file_path.h"
#include "base/functional/bind.h"
#include "base/functional/callback_helpers.h"
#include "base/memory/weak_ptr.h"
#include "base/task/bind_post_task.h"
#include "base/task/sequenced_task_runner.h"
#include "base/task/thread_pool.h"
#include "base/time/time.h"
#include "base/types/expected.h"
#include "components/viz/common/frame_sinks/copy_output_result.h"
#include "content/public/browser/render_widget_host_view.h"
#include "content/public/browser/web_contents.h"
#include "luzarix/browser/control/page_marks.h"
#include "luzarix/browser/control/result_delivery.h"
#include "luzarix/browser/control/whole_page.h"
#include "third_party/skia/include/core/SkBitmap.h"
#include "third_party/skia/include/core/SkCanvas.h"
#include "third_party/skia/include/core/SkColor.h"
#include "third_party/skia/include/core/SkImage.h"
#include "ui/gfx/codec/jpeg_codec.h"
#include "ui/gfx/codec/png_codec.h"
#include "ui/gfx/codec/webp_codec.h"
#include "ui/gfx/geometry/rect.h"
#include "ui/gfx/geometry/rect_conversions.h"
#include "ui/gfx/geometry/rect_f.h"
#include "ui/gfx/geometry/size.h"

namespace luzarix::control {

namespace {

constexpr base::TimeDelta kCopyTimeout = base::Seconds(10);
// How often a page without a frame yet (a new background tab) is asked again.
constexpr base::TimeDelta kRetry = base::Milliseconds(100);
constexpr int kDefaultQuality = 90;

// How the picture is wanted and who waits for it.
struct Output {
  std::string format = "png";
  int quality = kDefaultQuality;
  base::FilePath file;
  RpcReplyCallback reply;
  RpcErrorCallback fail;
};

struct Image {
  base::WeakPtr<content::WebContents> page;
  gfx::Rect source;
  // Of the picture; empty for the screen's own density.
  gfx::Size size;
  std::vector<PageMark> marks;
  base::TimeTicks deadline;
  // Keeps a background tab's frames coming while they are copied.
  base::ScopedClosureRunner capturing;
  Output output;
};

std::optional<std::vector<uint8_t>> Encode(const SkBitmap& bitmap,
                                           const std::string& format,
                                           int quality) {
  if (format == "jpeg") {
    return gfx::JPEGCodec::Encode(bitmap, quality);
  }
  if (format == "webp") {
    return gfx::WebpCodec::Encode(bitmap, quality);
  }
  return gfx::PNGCodec::EncodeBGRASkBitmap(bitmap,
                                           /*discard_transparency=*/true);
}

// The white of an empty tab where the page paints nothing.
SkBitmap OnWhite(const SkBitmap& picture) {
  SkBitmap out;
  if (!out.tryAllocN32Pixels(picture.width(), picture.height(),
                             /*isOpaque=*/true)) {
    return picture;
  }
  SkCanvas canvas(out);
  canvas.clear(SK_ColorWHITE);
  canvas.drawImage(picture.asImage(), 0, 0);
  return out;
}

Delivered EncodeAndDeliver(const SkBitmap& picture,
                           const std::string& format,
                           int quality,
                           const base::FilePath& file) {
  const SkBitmap bitmap = picture.isOpaque() ? picture : OnWhite(picture);
  const std::optional<std::vector<uint8_t>> bytes =
      Encode(bitmap, format, quality);
  if (!bytes) {
    return {{}, "the image could not be encoded"};
  }
  Delivered out = Deliver(file, *bytes);
  out.fields.Set("format", format);
  out.fields.Set("width", bitmap.width());
  out.fields.Set("height", bitmap.height());
  return out;
}

void OnDelivered(RpcReplyCallback reply,
                 RpcErrorCallback fail,
                 Delivered result) {
  if (result.problem) {
    std::move(fail).Run("resource", *result.problem);
    return;
  }
  std::move(reply).Run(std::move(result.fields));
}

void Send(Output output, SkBitmap bitmap) {
  bitmap.setImmutable();
  base::ThreadPool::PostTaskAndReplyWithResult(
      FROM_HERE, {base::MayBlock(), base::TaskPriority::USER_VISIBLE},
      base::BindOnce(&EncodeAndDeliver, bitmap, output.format, output.quality,
                     output.file),
      base::BindOnce(&OnDelivered, std::move(output.reply),
                     std::move(output.fail)));
}

void OnWholePage(Output output, base::expected<SkBitmap, std::string> taken) {
  if (!taken.has_value()) {
    std::move(output.fail).Run("internal_error", taken.error());
    return;
  }
  Send(std::move(output), std::move(taken).value());
}

void Copy(Image image);

void OnCopied(Image image, const content::CopyFromSurfaceResult& copied) {
  if (!copied.has_value() || copied->bitmap.drawsNothing()) {
    base::SequencedTaskRunner::GetCurrentDefault()->PostDelayedTask(
        FROM_HERE, base::BindOnce(&Copy, std::move(image)), kRetry);
    return;
  }
  Send(std::move(image.output), image.marks.empty()
                                    ? copied->bitmap
                                    : WithMarks(copied->bitmap, image.marks));
}

void Copy(Image image) {
  content::RenderWidgetHostView* view =
      image.page ? image.page->GetRenderWidgetHostView() : nullptr;
  if (!view || base::TimeTicks::Now() > image.deadline) {
    std::move(image.output.fail).Run("internal_error", "the page has no frame");
    return;
  }
  const gfx::Rect source = image.source;
  const gfx::Size size = image.size;
  view->CopyFromSurface(source, size, kCopyTimeout,
                        base::BindPostTaskToCurrentDefault(
                            base::BindOnce(&OnCopied, std::move(image))));
}

// The part of the view |clip| names, the whole view without one.
gfx::Rect SourceOf(const base::DictValue* clip, const gfx::Size& view) {
  const gfx::Rect whole(view);
  if (!clip) {
    return whole;
  }
  const auto side = [&](const char* name) {
    return static_cast<float>(clip->FindDouble(name).value_or(0));
  };
  gfx::Rect part = gfx::ToEnclosingRect(
      gfx::RectF(side("x"), side("y"), side("width"), side("height")));
  part.Intersect(whole);
  return part;
}

}  // namespace

void TakeScreenshot(PageCall call) {
  Output output;
  if (const std::string* format = call.params->FindString("format")) {
    output.format = *format;
  }
  output.quality = std::clamp(
      call.params->FindInt("quality").value_or(kDefaultQuality), 1, 100);
  output.file = DeliveryFile(*call.params);
  output.reply = std::move(call.reply);
  output.fail = std::move(call.fail);
  if (call.params->FindBool("full_page").value_or(false)) {
    CaptureWholePage(*call.page,
                     base::BindOnce(&OnWholePage, std::move(output)));
    return;
  }
  content::RenderWidgetHostView* view = call.page->GetRenderWidgetHostView();
  Image image;
  image.source = view ? SourceOf(call.params->FindDict("clip"),
                                 view->GetViewBounds().size())
                      : gfx::Rect();
  if (image.source.IsEmpty()) {
    std::move(output.fail)
        .Run(
            view ? "invalid_params" : "invalid_state",
            view ? "the clip is outside the viewport" : "the page has no view");
    return;
  }
  image.page = call.page->GetWeakPtr();
  if (const base::ListValue* marks = call.params->FindList("marks")) {
    image.marks = MarksOf(*marks);
    // One pixel is one unit of the page: a place in the picture is a place to
    // press.
    image.size = image.source.size();
  }
  image.deadline = base::TimeTicks::Now() + kCopyTimeout;
  image.capturing = call.page->IncrementCapturerCount(
      gfx::Size(), /*stay_hidden=*/true, /*stay_awake=*/false,
      /*is_activity=*/false);
  image.output = std::move(output);
  Copy(std::move(image));
}

}  // namespace luzarix::control
