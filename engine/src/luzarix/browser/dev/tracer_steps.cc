// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/dev/tracer_steps.h"

#include <optional>
#include <string>
#include <utility>

#include "base/files/file_util.h"
#include "base/functional/bind.h"
#include "base/json/json_writer.h"
#include "base/logging.h"
#include "base/memory/weak_ptr.h"
#include "base/task/thread_pool.h"
#include "content/public/browser/web_contents.h"
#include "luzarix/browser/dev/shown_page.h"
#include "luzarix/browser/tracer/snapshot.h"

namespace luzarix::dev {

namespace {

// Takes the snapshots one after another; deletes itself after writing.
class TracerRun {
 public:
  TracerRun(content::WebContents* contents,
            tracer::SnapshotRequest request,
            int repeat,
            base::FilePath path)
      : contents_(contents->GetWeakPtr()),
        request_(request),
        left_(repeat),
        path_(std::move(path)) {}
  TracerRun(const TracerRun&) = delete;
  TracerRun& operator=(const TracerRun&) = delete;

  void Next() {
    if (!contents_ || left_-- <= 0) {
      Write();
      return;
    }
    ++request_.revision;
    tracer::TakeSnapshot(
        contents_.get(), request_,
        base::BindOnce(&TracerRun::OnSnapshot, base::Unretained(this)));
  }

 private:
  void OnSnapshot(
      base::expected<tracer::Snapshot, tracer::SnapshotProblem> snapshot) {
    if (snapshot) {
      base::ListValue phases;
      phases.Append(snapshot->extraction.InMillisecondsF());
      phases.Append(snapshot->details.InMillisecondsF());
      phases.Append(snapshot->build.InMillisecondsF());
      times_.Append(std::move(phases));
      redacted_frames_ = snapshot->redacted_frames;
      model_ = std::move(snapshot->model);
    } else {
      ++failures_;
    }
    Next();
  }

  void Write() {
    base::DictValue out;
    out.Set("times_ms", std::move(times_));
    out.Set("failures", failures_);
    out.Set("redacted_frames", redacted_frames_);
    out.Set("model", std::move(model_));
    base::ThreadPool::PostTask(
        FROM_HERE, {base::MayBlock()},
        base::BindOnce(
            [](const base::FilePath& path, const std::string& text) {
              base::WriteFile(path, text);
            },
            path_, base::WriteJson(out).value_or("{}")));
    delete this;
  }

  base::WeakPtr<content::WebContents> contents_;
  tracer::SnapshotRequest request_;
  int left_;
  const base::FilePath path_;
  base::ListValue times_;
  base::DictValue model_;
  int failures_ = 0;
  int redacted_frames_ = 0;
};

}  // namespace

void StartTracerStep(const base::DictValue& step,
                     const base::FilePath& output) {
  content::WebContents* contents = ShownWebContents();
  const std::string* name = step.FindString("tracer");
  if (!contents || !name || output.empty()) {
    LOG(ERROR) << "luzarix dev driver: no page or output for the tracer step";
    return;
  }
  tracer::SnapshotRequest request;
  const std::string* scope = step.FindString("scope");
  request.scope = scope && *scope == "full" ? tracer::Scope::kFull
                                            : tracer::Scope::kInteractive;
  request.with_selectors = step.FindBool("selectors").value_or(true);
  auto* run =
      new TracerRun(contents, request, step.FindInt("repeat").value_or(1),
                    output.AppendASCII(*name + ".json"));
  run->Next();
}

}  // namespace luzarix::dev
