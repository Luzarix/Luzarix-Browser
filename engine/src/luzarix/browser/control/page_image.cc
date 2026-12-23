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
#include "components/viz/common/frame_sinks/copy_output_result.h"
#include "content/public/browser/render_widget_host_view.h"
#include "content/public/browser/web_contents.h"
#include "luzarix/browser/control/result_delivery.h"
#include "third_party/skia/include/core/SkBitmap.h"
#include "ui/gfx/codec/jpeg_codec.h"
#include "ui/gfx/codec/png_codec.h"
#include "ui/gfx/codec/webp_codec.h"
#include "ui/gfx/geometry/rect.h"
#include "ui/gfx/geometry/rect_conversions.h"
#include "ui/gfx/geometry/rect_f.h"

namespace luzarix::control {

namespace {

constexpr base::TimeDelta kCopyTimeout = base::Seconds(10);
// How often a page without a frame yet (a new background tab) is asked again.
constexpr base::TimeDelta kRetry = base::Milliseconds(100);
constexpr int kDefaultQuality = 90;

struct Image {
  base::WeakPtr<content::WebContents> page;
  gfx::Rect source;
  base::TimeTicks deadline;
  std::string format = "png";
  int quality = kDefaultQuality;
  base::FilePath file;
  // Keeps a background tab's frames coming while they are copied.
  base::ScopedClosureRunner capturing;
  RpcReplyCallback reply;
  RpcErrorCallback fail;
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

Delivered EncodeAndDeliver(const SkBitmap& bitmap,
                           const std::string& format,
                           int quality,
                           const base::FilePath& file) {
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

void Copy(Image image);

void OnCopied(Image image, const content::CopyFromSurfaceResult& copied) {
  if (!copied.has_value() || copied->bitmap.drawsNothing()) {
    base::SequencedTaskRunner::GetCurrentDefault()->PostDelayedTask(
        FROM_HERE, base::BindOnce(&Copy, std::move(image)), kRetry);
    return;
  }
  SkBitmap bitmap = copied->bitmap;
  bitmap.setImmutable();
  base::ThreadPool::PostTaskAndReplyWithResult(
      FROM_HERE, {base::MayBlock(), base::TaskPriority::USER_VISIBLE},
      base::BindOnce(&EncodeAndDeliver, bitmap, image.format, image.quality,
                     image.file),
      base::BindOnce(&OnDelivered, std::move(image.reply),
                     std::move(image.fail)));
}

void Copy(Image image) {
  content::RenderWidgetHostView* view =
      image.page ? image.page->GetRenderWidgetHostView() : nullptr;
  if (!view || base::TimeTicks::Now() > image.deadline) {
    std::move(image.fail).Run("internal_error", "the page has no frame");
    return;
  }
  const gfx::Rect source = image.source;
  view->CopyFromSurface(source, gfx::Size(), kCopyTimeout,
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
  if (call.params->FindBool("full_page").value_or(false)) {
    std::move(call.fail).Run("not_supported",
                             "this engine copies the viewport only");
    return;
  }
  content::RenderWidgetHostView* view = call.page->GetRenderWidgetHostView();
  const gfx::Rect source = view ? SourceOf(call.params->FindDict("clip"),
                                           view->GetViewBounds().size())
                                : gfx::Rect();
  if (source.IsEmpty()) {
    std::move(call.fail).Run(
        view ? "invalid_params" : "invalid_state",
        view ? "the clip is outside the viewport" : "the page has no view");
    return;
  }
  Image image;
  image.page = call.page->GetWeakPtr();
  image.source = source;
  image.deadline = base::TimeTicks::Now() + kCopyTimeout;
  if (const std::string* format = call.params->FindString("format")) {
    image.format = *format;
  }
  image.quality = std::clamp(
      call.params->FindInt("quality").value_or(kDefaultQuality), 1, 100);
  image.file = DeliveryFile(*call.params);
  image.capturing = call.page->IncrementCapturerCount(
      gfx::Size(), /*stay_hidden=*/true, /*stay_awake=*/false,
      /*is_activity=*/false);
  image.reply = std::move(call.reply);
  image.fail = std::move(call.fail);
  Copy(std::move(image));
}

}  // namespace luzarix::control
