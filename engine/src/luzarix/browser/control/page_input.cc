// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/control/page_input.h"

#include <optional>
#include <string>
#include <utility>

#include "base/functional/bind.h"
#include "base/rand_util.h"
#include "base/task/sequenced_task_runner.h"
#include "base/time/time.h"
#include "content/public/browser/render_frame_host.h"
#include "content/public/browser/render_widget_host_view.h"
#include "content/public/browser/visibility.h"
#include "content/public/browser/web_contents.h"
#include "luzarix/browser/control/drawn_document.h"
#include "luzarix/browser/input/window_focus.h"
#include "luzarix/browser/window/page_popups.h"

namespace luzarix::control {

namespace {

// A page whose style sheets do not arrive draws nothing.
constexpr base::TimeDelta kLongest = base::Seconds(10);
// From the first drawing to the moment the screen shows it, which a page can
// read (`first-paint`): no press of a person is ahead of that.
constexpr base::TimeDelta kUntilSeen = base::Milliseconds(100);
constexpr base::TimeDelta kBetweenLooks = base::Milliseconds(20);
// How long a person looks at a window they brought back before they press.
constexpr base::TimeDelta kShortestLook = base::Milliseconds(400);
constexpr base::TimeDelta kLongestLook = base::Milliseconds(900);

}  // namespace

PageInput::PageInput(content::WebContents* page)
    : content::WebContentsUserData<PageInput>(*page) {}

PageInput::~PageInput() {
  // The page is going away: the calls are answered, but not from in here.
  for (Play& play : waiting_) {
    base::SequencedTaskRunner::GetCurrentDefault()->PostTask(
        FROM_HERE, base::BindOnce(std::move(play), false));
  }
}

// static
PageInput& PageInput::Of(content::WebContents& page) {
  return *GetOrCreateForWebContents(&page);
}

void PageInput::Attend() {
  if (input::AttendPage(&GetWebContents())) {
    looked_at_ = base::TimeTicks::Now() +
                 base::RandTimeDelta(kShortestLook, kLongestLook);
  }
}

void PageInput::Take(bool pressing, Play play) {
  if (waiting_.empty() && (!pressing || IsReady())) {
    std::move(play).Run(true);
    return;
  }
  waiting_.push_back(std::move(play));
  if (waiting_.size() == 1) {
    limit_.Start(FROM_HERE, kLongest,
                 base::BindOnce(&PageInput::Release, base::Unretained(this),
                                /*ready=*/false));
    looks_.Start(FROM_HERE, kBetweenLooks, this, &PageInput::Look);
    Look();
  }
}

bool PageInput::IsReady() {
  if (base::TimeTicks::Now() < looked_at_) {
    return false;
  }
  content::WebContents& page = GetWebContents();
  content::RenderWidgetHostView* const view = page.GetRenderWidgetHostView();
  if (!view || page.GetVisibility() != content::Visibility::VISIBLE) {
    return true;
  }
  const std::optional<base::TimeTicks> drawn =
      DrawnSince(*page.GetPrimaryMainFrame());
  // What is open in front of the page takes the input, drawn page or not.
  return (drawn && base::TimeTicks::Now() - *drawn >= kUntilSeen) ||
         !window::OpenPopups(view).empty();
}

void PageInput::Look() {
  if (IsReady()) {
    Release(/*ready=*/true);
    return;
  }
  // A document that came meanwhile is asked as well.
  content::RenderFrameHost& frame = *GetWebContents().GetPrimaryMainFrame();
  if (!DrawnSince(frame) && asked_.AsRenderFrameHostIfValid() != &frame) {
    asked_ = frame.GetWeakDocumentPtr();
    WhenDrawn(frame,
              base::BindOnce(&PageInput::OnDrawn, weak_factory_.GetWeakPtr()));
  }
}

void PageInput::OnDrawn(bool drawn) {
  if (!drawn) {
    // It had no process yet, or is gone: the next look asks again.
    asked_ = content::WeakDocumentPtr();
  }
}

void PageInput::Release(bool ready) {
  limit_.Stop();
  looks_.Stop();
  // The input may close the page.
  std::vector<Play> plays = std::exchange(waiting_, {});
  for (Play& play : plays) {
    std::move(play).Run(ready);
  }
}

bool Presses(std::string_view kind, const base::DictValue& event) {
  const std::string* const name = event.FindString("action");
  const std::string_view action = name ? *name : std::string_view();
  if (kind == "mouse") {
    return action == "down" || action == "click";
  }
  if (kind == "key") {
    return action != "up";
  }
  if (kind == "touch") {
    return action == "start";
  }
  return kind == "wheel" || kind == "text";
}

WEB_CONTENTS_USER_DATA_KEY_IMPL(PageInput);

}  // namespace luzarix::control
