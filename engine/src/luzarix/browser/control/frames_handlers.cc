// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/control/frames_handlers.h"

#include <cstdint>
#include <utility>

#include "base/functional/bind.h"
#include "base/rand_util.h"
#include "base/strings/string_number_conversions.h"
#include "base/strings/string_util.h"
#include "base/strings/stringprintf.h"
#include "base/strings/utf_string_conversions.h"
#include "content/public/browser/render_frame_host.h"
#include "content/public/browser/render_widget_host_view.h"
#include "content/public/browser/web_contents.h"
#include "luzarix/browser/capture/page_capture.h"
#include "luzarix/browser/control/page_lookup.h"
#include "luzarix/core/frames/ring_writer.h"

namespace luzarix::control {

namespace {

constexpr char kRingPrefix[] = "Local\\luzarix-browser-frames-";
constexpr int kDefaultFps = 60;
constexpr int kMaxFps = 240;

// Rings live in the session namespace: a name no other host can be using.
std::string NewRingName() {
  return kRingPrefix +
         base::ToLowerASCII(base::HexEncode(base::RandBytesAsVector(8)));
}

void Open(OpenContext& ctx,
          const RpcEventCallback& emit,
          const base::DictValue& params,
          RpcReplyCallback reply,
          RpcErrorCallback fail) {
  content::WebContents* page = ResolvePage(ctx, params.FindString("page"));
  if (!page) {
    std::move(fail).Run("not_found", "no such page");
    return;
  }
  const std::string* kind = params.FindString("kind");
  if (!kind || (*kind != "ring" && *kind != "texture")) {
    std::move(fail).Run("invalid_params", "kind must be ring or texture");
    return;
  }
  const int fps = params.FindInt("max_fps").value_or(kDefaultFps);
  if (fps < 1 || fps > kMaxFps) {
    std::move(fail).Run("invalid_params", "max_fps must be 1 to 240");
    return;
  }
  gfx::Size max_size;
  if (const base::DictValue* limit = params.FindDict("max_size")) {
    max_size = gfx::Size(limit->FindInt("width").value_or(0),
                         limit->FindInt("height").value_or(0));
    if (max_size.IsEmpty()) {
      std::move(fail).Run("invalid_params",
                          "max_size needs a width and a height");
      return;
    }
  }
  const std::string name = NewRingName();
  const std::string id = base::StringPrintf("fr-%d", ctx.next_frames_seq++);
  auto delivery = std::make_unique<FramesDelivery>(
      page, base::UTF8ToWide(name), fps, *kind == "texture", max_size,
      ctx.profile_id, id, emit);
  if (!delivery->capturing()) {
    std::move(fail).Run("resource", "the page has no view to capture");
    return;
  }
  const gfx::Size size = delivery->size();
  ctx.frames[id] = std::move(delivery);
  const size_t ring_bytes =
      size.IsEmpty() ? 0
                     : core::frames::RingWriter::RingSize(
                           static_cast<uint32_t>(size.width()),
                           static_cast<uint32_t>(size.height()));
  std::move(reply).Run(base::DictValue()
                           .Set("frames", id)
                           .Set("kind", *kind)
                           .Set("name", name)
                           .Set("size_bytes", static_cast<double>(ring_bytes))
                           .Set("layout", "lfr/1")
                           .Set("width", size.width())
                           .Set("height", size.height()));
}

void Close(OpenContext& ctx,
           const base::DictValue& params,
           RpcReplyCallback reply,
           RpcErrorCallback fail) {
  const std::string* id = params.FindString("frames");
  if (!id || !ctx.frames.erase(*id)) {
    std::move(fail).Run("not_found", "no such frame delivery");
    return;
  }
  std::move(reply).Run(base::DictValue());
}

}  // namespace

FramesDelivery::FramesDelivery(content::WebContents* page,
                               std::wstring ring_name,
                               int max_fps,
                               bool textures,
                               gfx::Size max_size,
                               std::string profile,
                               std::string id,
                               RpcEventCallback emit)
    : content::WebContentsObserver(page),
      ring_name_(std::move(ring_name)),
      max_fps_(max_fps),
      textures_(textures),
      max_size_(max_size),
      profile_(std::move(profile)),
      id_(std::move(id)),
      emit_(std::move(emit)) {
  Restart();
  stats_timer_.Start(FROM_HERE, base::Seconds(1),
                     base::BindRepeating(&FramesDelivery::SendStats,
                                         base::Unretained(this)));
}

void FramesDelivery::SendStats() {
  if (!capture_) {
    return;
  }
  const uint64_t total = earlier_frames_ + capture_->frames();
  const uint64_t fresh = total - reported_frames_;
  reported_frames_ = total;
  // The writer never drops a frame: a slow reader reads the newest one.
  emit_.Run("frames.stats",
            base::DictValue()
                .Set("profile", profile_)
                .Set("frames", id_)
                .Set("fps", static_cast<double>(fresh))
                .Set("dropped", 0)
                .Set("latency_ms", capture_->last_latency_ms()));
}

FramesDelivery::~FramesDelivery() = default;

gfx::Size FramesDelivery::size() const {
  return capture_ ? capture_->size() : gfx::Size();
}

void FramesDelivery::Restart() {
  // The old ring is closed (its readers reopen by name) before the new
  // capture takes the name again.
  if (capture_) {
    earlier_frames_ += capture_->frames();
  }
  capture_.reset();
  view_ = web_contents() ? web_contents()->GetRenderWidgetHostView() : nullptr;
  if (view_) {
    capture_ = std::make_unique<capture::PageCapture>(
        view_.get(), ring_name_, max_fps_, textures_, max_size_);
  }
}

void FramesDelivery::RenderFrameHostChanged(
    content::RenderFrameHost* old_host,
    content::RenderFrameHost* new_host) {
  if (new_host && new_host->IsInPrimaryMainFrame() &&
      new_host->GetView() != view_) {
    Restart();
  }
}

void FramesDelivery::PrimaryPageChanged(content::Page& page) {
  if (web_contents()->GetRenderWidgetHostView() != view_) {
    Restart();
  }
}

void FramesDelivery::PrimaryMainFrameRenderProcessGone(
    base::TerminationStatus status) {
  capture_.reset();
  view_ = nullptr;
}

void FramesDelivery::WebContentsDestroyed() {
  capture_.reset();
  view_ = nullptr;
}

bool IsFramesMethod(std::string_view method) {
  return method == "frames.open" || method == "frames.close";
}

void DispatchFramesMethod(ContextRegistry& registry,
                          std::string_view method,
                          const base::DictValue& params,
                          RpcReplyCallback reply,
                          RpcErrorCallback fail) {
  const std::string* profile_id = params.FindString("profile");
  OpenContext* ctx = profile_id ? registry.Find(*profile_id) : nullptr;
  if (!ctx) {
    std::move(fail).Run("not_found", "unknown context");
    return;
  }
  if (method == "frames.open") {
    Open(*ctx, registry.emitter(), params, std::move(reply), std::move(fail));
  } else {
    Close(*ctx, params, std::move(reply), std::move(fail));
  }
}

}  // namespace luzarix::control
