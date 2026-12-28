// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/control/input_handlers.h"

#include <algorithm>
#include <optional>
#include <string>
#include <utility>
#include <vector>

#include "base/files/file_path.h"
#include "base/functional/bind.h"
#include "base/memory/weak_ptr.h"
#include "chrome/browser/profiles/profile.h"
#include "content/public/browser/web_contents.h"
#include "luzarix/browser/control/input_events.h"
#include "luzarix/browser/control/input_schedule.h"
#include "luzarix/browser/control/page_input.h"
#include "luzarix/browser/control/page_lookup.h"
#include "luzarix/browser/control/pointer_events.h"
#include "luzarix/browser/input/native_input.h"
#include "luzarix/browser/input/window_focus.h"
#include "luzarix/browser/model/context_models.h"
#include "ui/events/event_constants.h"
#include "ui/gfx/geometry/point_f.h"

namespace luzarix::control {

namespace {

// `input.carry` {profile, page?, files, x, y}: the pointer comes with files.
void Carry(content::WebContents* page,
           const base::DictValue& params,
           Pointer& pointer,
           RpcReplyCallback reply,
           RpcErrorCallback fail) {
  std::vector<base::FilePath> files;
  if (const base::ListValue* names = params.FindList("files")) {
    for (const base::Value& name : *names) {
      if (name.is_string()) {
        files.push_back(base::FilePath::FromUTF8Unsafe(name.GetString()));
      }
    }
  }
  const gfx::PointF at = PointOf(params);
  if (files.empty() ||
      !std::ranges::all_of(files, &base::FilePath::IsAbsolute)) {
    std::move(fail).Run("invalid_params",
                        "absolute paths of files are required");
    return;
  }
  if (!input::CarryFiles(page->GetRenderWidgetHostView(), at, files)) {
    std::move(fail).Run("conflict", "another drag is under way");
    return;
  }
  pointer.held |= ui::EF_LEFT_MOUSE_BUTTON;
  pointer.page = page->GetWeakPtr();
  pointer.at = at;
  std::move(reply).Run(base::DictValue());
}

const core::KeyboardLayout& LayoutOf(OpenContext& ctx) {
  const core::DeviceModel* model = model::ModelFor(ctx.profile);
  return model ? core::LayoutOf(*model) : core::AmericanLayout();
}

// One event in its turn (PageInput).
void PlayOne(base::WeakPtr<content::WebContents> page,
             const std::string& kind,
             const base::DictValue& event,
             const core::KeyboardLayout& layout,
             scoped_refptr<Pointer> pointer,
             RpcReplyCallback reply,
             RpcErrorCallback fail,
             bool ready) {
  if (!page || !ready) {
    std::move(fail).Run(page ? "timeout" : "not_found",
                        page ? kNothingDrawn : "the page was closed");
    return;
  }
  const std::optional<std::string> problem =
      PlayInputEvent(page.get(), kind, event, layout, *pointer);
  if (problem) {
    std::move(fail).Run("invalid_params", *problem);
    return;
  }
  std::move(reply).Run(base::DictValue());
}

}  // namespace

bool IsInputMethod(std::string_view method) {
  return method.starts_with("input.");
}

void DispatchInputMethod(ContextRegistry& registry,
                         std::string_view method,
                         const base::DictValue& params,
                         RpcReplyCallback reply,
                         RpcErrorCallback fail) {
  const std::string* profile_id = params.FindString("profile");
  OpenContext* ctx = profile_id ? registry.Find(*profile_id) : nullptr;
  content::WebContents* page =
      ctx ? ResolvePage(*ctx, params.FindString("page")) : nullptr;
  if (!page) {
    std::move(fail).Run("not_found", ctx ? "no such page" : "unknown context");
    return;
  }
  std::string_view kind = method.substr(6);
  PageInput::Of(*page).Attend();
  if (kind != "key" && kind != "text") {
    input::TakePointer(page);
  }
  if (kind == "schedule") {
    const base::ListValue* events = params.FindList("events");
    if (!events || !ScheduleIsValid(*events)) {
      std::move(fail).Run("invalid_params", "malformed schedule");
      return;
    }
    PlaySchedule(*page, events->Clone(), LayoutOf(*ctx), ctx->pointer,
                 std::move(reply), std::move(fail));
    return;
  }
  if (kind == "carry") {
    Carry(page, params, *ctx->pointer, std::move(reply), std::move(fail));
    return;
  }
  // `input.text` and `input.move_to` have their event as the params.
  base::DictValue own_event;
  const base::DictValue* event = params.FindDict("event");
  if (kind == "text" && params.FindString("text")) {
    own_event.Set("text", *params.FindString("text"));
    event = &own_event;
  } else if (kind == "move_to") {
    own_event.Set("action", "move");
    own_event.Set("x", params.FindDouble("x").value_or(0));
    own_event.Set("y", params.FindDouble("y").value_or(0));
    event = &own_event;
    kind = "mouse";
  }
  if (!event) {
    std::move(fail).Run("not_supported",
                        std::string(method) + " is not served by this engine");
    return;
  }
  PageInput::Of(*page).Take(
      Presses(kind, *event),
      base::BindOnce(&PlayOne, page->GetWeakPtr(), std::string(kind),
                     event->Clone(), LayoutOf(*ctx), ctx->pointer,
                     std::move(reply), std::move(fail)));
}

}  // namespace luzarix::control
