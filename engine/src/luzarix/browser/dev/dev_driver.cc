// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/dev/dev_driver.h"

#include <memory>
#include <optional>
#include <string>
#include <utility>

#include "base/command_line.h"
#include "base/files/file_path.h"
#include "base/files/file_util.h"
#include "base/functional/bind.h"
#include "base/json/json_reader.h"
#include "base/json/json_writer.h"
#include "base/logging.h"
#include "base/strings/utf_string_conversions.h"
#include "base/task/sequenced_task_runner.h"
#include "base/task/thread_pool.h"
#include "base/time/time.h"
#include "base/values.h"
#include "luzarix/browser/capture/page_capture.h"
#include "luzarix/browser/dev/input_steps.h"
#include "luzarix/browser/dev/pictures.h"
#include "luzarix/browser/dev/shown_page.h"
#include "luzarix/browser/dev/tracer_steps.h"

namespace luzarix::dev {

namespace {

constexpr char kActionsSwitch[] = "luzarix-dev-actions";
constexpr char kOutputSwitch[] = "luzarix-dev-output";
// Pause after a step that is not a wait, so its effect can settle.
constexpr base::TimeDelta kStepPause = base::Milliseconds(50);

// Runs the steps one after another on the UI thread; deletes itself after the
// last one.
class DevDriver {
 public:
  DevDriver(base::ListValue steps, base::FilePath output)
      : steps_(std::move(steps)), output_(std::move(output)) {}
  DevDriver(const DevDriver&) = delete;
  DevDriver& operator=(const DevDriver&) = delete;

  void RunNext() {
    if (next_ >= steps_.size()) {
      WriteMarks();
      // A running capture keeps the driver until the process ends.
      if (!capture_) {
        delete this;
      }
      return;
    }
    const base::DictValue* step = steps_[next_++].GetIfDict();
    const base::TimeDelta pause = step ? Run(*step) : kStepPause;
    base::SequencedTaskRunner::GetCurrentDefault()->PostDelayedTask(
        FROM_HERE, base::BindOnce(&DevDriver::RunNext, base::Unretained(this)),
        pause);
  }

 private:
  base::TimeDelta Run(const base::DictValue& step) {
    if (std::optional<int> wait = step.FindInt("wait_ms")) {
      return base::Milliseconds(*wait);
    }
    if (RunInputStep(step)) {
      // When each input step was handed to the window: the page compares
      // its handlers' times (input latency, spike A-03).
      base::DictValue mark;
      mark.Set("step", static_cast<int>(next_ - 1));
      mark.Set("ms", base::Time::Now().InMillisecondsFSinceUnixEpoch());
      marks_.Append(std::move(mark));
    } else if (const std::string* name = step.FindString("snapshot")) {
      TakePictures(output_, *name);
    } else if (step.FindString("tracer")) {
      StartTracerStep(step, output_);
    } else if (const std::string* ring = step.FindString("frames")) {
      StartFrames(*ring, step.FindInt("fps").value_or(60),
                  step.FindBool("textures").value_or(false));
    }
    return kStepPause;
  }

  void StartFrames(const std::string& ring, int fps, bool textures) {
    content::RenderWidgetHostView* view = ShownPageView();
    if (!view || fps <= 0) {
      LOG(ERROR) << "luzarix dev driver: no page to capture";
      return;
    }
    capture_ = std::make_unique<capture::PageCapture>(
        view, base::UTF8ToWide(ring), fps, textures);
  }

  void WriteMarks() {
    if (marks_.empty() || output_.empty()) {
      return;
    }
    base::ThreadPool::PostTask(
        FROM_HERE, {base::MayBlock()},
        base::BindOnce(
            [](const base::FilePath& path, const std::string& text) {
              base::WriteFile(path, text);
            },
            output_.AppendASCII("injected.json"),
            base::WriteJson(marks_).value_or("[]")));
  }

  base::ListValue steps_;
  base::ListValue marks_;
  size_t next_ = 0;
  const base::FilePath output_;
  std::unique_ptr<capture::PageCapture> capture_;
};

}  // namespace

void StartDevDriverIfAsked() {
#if !defined(OFFICIAL_BUILD)
  const base::CommandLine* command_line =
      base::CommandLine::ForCurrentProcess();
  if (!command_line->HasSwitch(kActionsSwitch)) {
    return;
  }
  base::ThreadPool::PostTaskAndReplyWithResult(
      FROM_HERE, {base::MayBlock(), base::TaskPriority::USER_VISIBLE},
      base::BindOnce(
          [](const base::FilePath& path) {
            std::string text;
            if (!base::ReadFileToString(path, &text)) {
              LOG(ERROR) << "luzarix dev driver: cannot read " << path;
            }
            return text;
          },
          command_line->GetSwitchValuePath(kActionsSwitch)),
      base::BindOnce(
          [](base::FilePath output, std::string text) {
            std::optional<base::ListValue> steps =
                base::JSONReader::ReadList(text, base::JSON_PARSE_RFC);
            if (!steps) {
              LOG(ERROR) << "luzarix dev driver: the steps are not a list";
              return;
            }
            (new DevDriver(std::move(*steps), std::move(output)))->RunNext();
          },
          command_line->GetSwitchValuePath(kOutputSwitch)));
#endif
}

}  // namespace luzarix::dev
