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
#include "base/time/time.h"
#include "base/timer/timer.h"
#include "chrome/browser/profiles/profile.h"
#include "content/public/browser/browser_task_traits.h"
#include "content/public/browser/browser_thread.h"
#include "content/public/browser/web_contents.h"
#include "luzarix/browser/control/input_events.h"
#include "luzarix/browser/control/page_lookup.h"
#include "luzarix/browser/control/pointer_events.h"
#include "luzarix/browser/input/native_input.h"
#include "luzarix/browser/model/context_models.h"
#include "ui/events/event_constants.h"
#include "ui/gfx/geometry/point_f.h"

namespace luzarix::control {

namespace {

// Plays a checked schedule: each event at its `at_ms` after the start, on the
// UI thread; answers with {played, duration_ms} once the last one ran. The
// events of a mouse are 8 ms apart, half the step of an ordinary timer: a page
// would read two of them at one moment (getCoalescedEvents()), so the timer is
// the precise one. When the thread was busy past the next move, only the last
// place counts, as Windows tells a window that comes late to its messages. The
// time around a press and between keys is the hand's own and never shrinks:
// what comes late there moves all that follows. The events go before other work
// of the thread, as those of Windows do: a page that floods the browser with
// history entries would hold them up for a third of a second.
class SchedulePlayer {
 public:
  SchedulePlayer(content::WebContents* page,
                 base::ListValue events,
                 const core::KeyboardLayout& layout,
                 scoped_refptr<Pointer> pointer,
                 RpcReplyCallback reply,
                 RpcErrorCallback fail)
      : page_(page->GetWeakPtr()),
        events_(std::move(events)),
        layout_(layout),
        pointer_(std::move(pointer)),
        reply_(std::move(reply)),
        fail_(std::move(fail)),
        begin_(base::TimeTicks::Now()),
        start_(begin_) {
    timer_.SetTaskRunner(content::GetUIThreadTaskRunner(
        {content::BrowserTaskType::kUserInput}));
  }

  void Schedule() {
    if (next_ == events_.size()) {
      std::move(reply_).Run(
          base::DictValue()
              .Set("played", static_cast<int>(next_))
              .Set("duration_ms",
                   static_cast<int>(
                       (base::TimeTicks::Now() - begin_).InMilliseconds())));
      delete this;
      return;
    }
    timer_.Start(FROM_HERE, start_ + At(next_), this, &SchedulePlayer::PlayNext,
                 base::subtle::DelayPolicy::kPrecise);
  }

 private:
  // When the event |index| is due, after the start.
  base::TimeDelta At(size_t index) const {
    return base::Milliseconds(*events_[index].GetDict().FindInt("at_ms"));
  }

  // Whether there is an event |index| that moves the mouse.
  bool Moves(size_t index) const {
    if (index >= events_.size()) {
      return false;
    }
    const base::DictValue& event = *events_[index].GetDict().FindDict("event");
    const std::string* action = event.FindString("action");
    return *event.FindString("kind") == "mouse" && action && *action == "move";
  }

  void PlayNext() {
    if (!page_) {
      std::move(fail_).Run("not_found", "the page closed during the schedule");
      delete this;
      return;
    }
    const base::TimeTicks now = base::TimeTicks::Now();
    while (Moves(next_) && Moves(next_ + 1) && start_ + At(next_ + 1) <= now) {
      ++next_;
    }
    if (!Moves(next_) || !Moves(next_ + 1)) {
      start_ = std::max(start_, now - At(next_));
    }
    const base::DictValue& event = *events_[next_].GetDict().FindDict("event");
    const std::optional<std::string> problem = PlayInputEvent(
        page_.get(), *event.FindString("kind"), event, layout_, *pointer_);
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
  core::KeyboardLayout layout_;
  scoped_refptr<Pointer> pointer_;
  RpcReplyCallback reply_;
  RpcErrorCallback fail_;
  const base::TimeTicks begin_;
  // What `at_ms` counts from: |begin_| and what the hand was held up since.
  base::TimeTicks start_;
  size_t next_ = 0;
  base::DeadlineTimer timer_;
};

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

const core::KeyboardLayout& LayoutOf(OpenContext& ctx) {
  const core::DeviceModel* model = model::ModelFor(ctx.profile);
  return model ? core::LayoutOf(*model) : core::AmericanLayout();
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
    (new SchedulePlayer(page, events->Clone(), LayoutOf(*ctx), ctx->pointer,
                        std::move(reply), std::move(fail)))
        ->Schedule();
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
  const std::optional<std::string> problem =
      PlayInputEvent(page, kind, *event, LayoutOf(*ctx), *ctx->pointer);
  if (problem) {
    std::move(fail).Run("invalid_params", *problem);
    return;
  }
  std::move(reply).Run(base::DictValue());
}

}  // namespace luzarix::control
