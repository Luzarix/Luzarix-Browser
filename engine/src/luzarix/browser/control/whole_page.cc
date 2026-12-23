// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/control/whole_page.h"

#include <string>
#include <utility>

#include "base/functional/bind.h"
#include "base/functional/callback.h"
#include "base/memory/weak_ptr.h"
#include "base/task/sequenced_task_runner.h"
#include "base/time/time.h"
#include "base/timer/timer.h"
#include "components/page_content_annotations/content/page_content_screenshot_service.h"
#include "content/public/browser/web_contents.h"
#include "third_party/skia/include/core/SkBitmap.h"

namespace luzarix::control {

namespace {

constexpr base::TimeDelta kTimeout = base::Seconds(30);

// One picture. Has a service of its own, so the process that draws the picture
// ends with it. Deletes itself after the answer.
class WholePage {
 public:
  explicit WholePage(WholePageCallback done) : done_(std::move(done)) {}
  WholePage(const WholePage&) = delete;
  WholePage& operator=(const WholePage&) = delete;

  void Take(content::WebContents& page) {
    // The service is silent when its process ends early.
    timer_.Start(FROM_HERE, kTimeout, this, &WholePage::OnTimeout);
    page_content_annotations::PageContentScreenshotService::RequestParams
        params;
    params.scale_factor = 1.0;
    params.max_per_capture_bytes = 0;
    service_.RequestScreenshot(
        &page, std::move(params),
        base::BindOnce(&WholePage::OnTaken, weak_factory_.GetWeakPtr()));
  }

 private:
  void OnTaken(base::expected<const SkBitmap*, std::string> taken) {
    if (taken.has_value()) {
      Finish(*taken.value());
    } else {
      Finish(base::unexpected(taken.error()));
    }
  }

  void OnTimeout() {
    Finish(base::unexpected(std::string("the page took too long")));
  }

  void Finish(base::expected<SkBitmap, std::string> result) {
    timer_.Stop();
    weak_factory_.InvalidateWeakPtrs();
    std::move(done_).Run(std::move(result));
    // Not at once: the service may be calling.
    base::SequencedTaskRunner::GetCurrentDefault()->DeleteSoon(FROM_HERE, this);
  }

  WholePageCallback done_;
  base::OneShotTimer timer_;
  page_content_annotations::PageContentScreenshotService service_;
  base::WeakPtrFactory<WholePage> weak_factory_{this};
};

}  // namespace

void CaptureWholePage(content::WebContents& page, WholePageCallback done) {
  (new WholePage(std::move(done)))->Take(page);
}

}  // namespace luzarix::control
