// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/control/input_schedule.h"

#include <algorithm>
#include <optional>
#include <string>
#include <utility>

#include "base/functional/bind.h"
#include "base/memory/weak_ptr.h"
#include "base/time/time.h"
#include "base/timer/timer.h"
#include "content/public/browser/browser_task_traits.h"
#include "content/public/browser/browser_thread.h"
#include "content/public/browser/web_contents.h"
#include "luzarix/browser/control/input_events.h"
#include "luzarix/browser/control/page_input.h"
#include "luzarix/browser/control/pointer_events.h"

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
    timer_.SetTaskRunner(
        content::GetUIThreadTaskRunner({content::BrowserTaskType::kUserInput}));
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
    timer_.Start(FROM_HERE, start_ + At(next_), this, &SchedulePlayer::Due,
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

  // The next event is due: it is played when the page takes it.
  void Due() {
    if (!page_) {
      PlayNext(/*ready=*/false);
      return;
    }
    const base::DictValue& event = *events_[next_].GetDict().FindDict("event");
    PageInput::Of(*page_).Take(
        Presses(*event.FindString("kind"), event),
        base::BindOnce(&SchedulePlayer::PlayNext, base::Unretained(this)));
  }

  void PlayNext(bool ready) {
    if (!page_ || !ready) {
      std::move(fail_).Run(
          page_ ? "timeout" : "not_found",
          page_ ? kNothingDrawn : "the page closed during the schedule");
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

}  // namespace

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

void PlaySchedule(content::WebContents& page,
                  base::ListValue events,
                  const core::KeyboardLayout& layout,
                  scoped_refptr<Pointer> pointer,
                  RpcReplyCallback reply,
                  RpcErrorCallback fail) {
  (new SchedulePlayer(&page, std::move(events), layout, std::move(pointer),
                      std::move(reply), std::move(fail)))
      ->Schedule();
}

}  // namespace luzarix::control
