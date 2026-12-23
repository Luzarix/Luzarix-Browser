// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/control/input_handlers.h"

#include <algorithm>
#include <optional>
#include <string>
#include <utility>

#include "base/functional/bind.h"
#include "base/memory/weak_ptr.h"
#include "base/task/sequenced_task_runner.h"
#include "base/time/time.h"
#include "chrome/browser/profiles/profile.h"
#include "content/public/browser/web_contents.h"
#include "luzarix/browser/control/input_events.h"
#include "luzarix/browser/control/page_lookup.h"
#include "luzarix/browser/model/context_models.h"

namespace luzarix::control {

namespace {

constexpr char kDefaultLayout[] = "en-US";

// Plays a checked schedule: each event at its `at_ms` after the start, on the
// UI thread; answers with {played, duration_ms} once the last one ran.
class SchedulePlayer {
 public:
  SchedulePlayer(content::WebContents* page,
                 base::ListValue events,
                 std::string layout,
                 RpcReplyCallback reply,
                 RpcErrorCallback fail)
      : page_(page->GetWeakPtr()),
        events_(std::move(events)),
        layout_(std::move(layout)),
        reply_(std::move(reply)),
        fail_(std::move(fail)),
        start_(base::TimeTicks::Now()) {}

  void Schedule() {
    if (next_ == events_.size()) {
      std::move(reply_).Run(
          base::DictValue()
              .Set("played", static_cast<int>(next_))
              .Set("duration_ms",
                   static_cast<int>(
                       (base::TimeTicks::Now() - start_).InMilliseconds())));
      delete this;
      return;
    }
    const int at_ms = *events_[next_].GetDict().FindInt("at_ms");
    const base::TimeDelta wait =
        std::max(base::TimeDelta(),
                 start_ + base::Milliseconds(at_ms) - base::TimeTicks::Now());
    base::SequencedTaskRunner::GetCurrentDefault()->PostDelayedTask(
        FROM_HERE,
        base::BindOnce(&SchedulePlayer::PlayNext, base::Unretained(this)),
        wait);
  }

 private:
  void PlayNext() {
    if (!page_) {
      std::move(fail_).Run("not_found", "the page closed during the schedule");
      delete this;
      return;
    }
    const base::DictValue& event = *events_[next_].GetDict().FindDict("event");
    const std::optional<std::string> problem = PlayInputEvent(
        page_.get(), *event.FindString("kind"), event, layout_, held_);
    if (problem) {
      std::move(fail_).Run("invalid_params",
                           "event " + std::to_string(next_) + ": " + *problem);
      delete this;
      return;
    }
    ++next_;
    Schedule();
  }

  base::WeakPtr<content::WebContents> page_;
  base::ListValue events_;
  std::string layout_;
  RpcReplyCallback reply_;
  RpcErrorCallback fail_;
  base::TimeTicks start_;
  size_t next_ = 0;
  int held_ = 0;
};

// Every item has a non-decreasing `at_ms` and an `event` with a `kind`.
bool ScheduleIsValid(const base::ListValue& events) {
  int last = 0;
  for (const base::Value& item : events) {
    const base::DictValue* dict = item.GetIfDict();
    const std::optional<int> at_ms =
        dict ? dict->FindInt("at_ms") : std::nullopt;
    const base::DictValue* event = dict ? dict->FindDict("event") : nullptr;
    if (!at_ms || *at_ms < last || !event || !event->FindString("kind")) {
      return false;
    }
    last = *at_ms;
  }
  return true;
}

std::string LayoutOf(OpenContext& ctx) {
  const core::DeviceModel* model = model::ModelFor(ctx.profile);
  return model && !model->keyboard_layout.empty() ? model->keyboard_layout
                                                  : kDefaultLayout;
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
  if (kind == "schedule") {
    const base::ListValue* events = params.FindList("events");
    if (!events || !ScheduleIsValid(*events)) {
      std::move(fail).Run("invalid_params", "malformed schedule");
      return;
    }
    (new SchedulePlayer(page, events->Clone(), LayoutOf(*ctx), std::move(reply),
                        std::move(fail)))
        ->Schedule();
    return;
  }
  // `input.text` and `input.move_to` carry their event as the params.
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
  const std::optional<std::string> problem =
      PlayInputEvent(page, kind, *event, LayoutOf(*ctx), ctx->held_buttons);
  if (problem) {
    std::move(fail).Run("invalid_params", *problem);
    return;
  }
  std::move(reply).Run(base::DictValue());
}

}  // namespace luzarix::control
