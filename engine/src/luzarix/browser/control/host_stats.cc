// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/control/host_stats.h"

#include <cstdint>
#include <memory>
#include <optional>
#include <string>
#include <string_view>
#include <utility>
#include <vector>

#include "base/functional/bind.h"
#include "base/process/process.h"
#include "base/process/process_metrics.h"
#include "base/task/sequenced_task_runner.h"
#include "base/time/time.h"
#include "build/build_config.h"
#include "content/public/browser/browser_child_process_host_iterator.h"
#include "content/public/browser/browser_context.h"
#include "content/public/browser/child_process_data.h"
#include "content/public/browser/render_process_host.h"
#include "luzarix/browser/control/process_kinds.h"

namespace luzarix::control {

namespace {

constexpr base::TimeDelta kMeasured = base::Seconds(1);

// A process between the two readings of its processor time.
struct Measured {
  base::DictValue entry;
  std::unique_ptr<base::ProcessMetrics> metrics;
  std::optional<base::TimeDelta> processor_time;
};

std::unique_ptr<base::ProcessMetrics> MetricsOf(const base::Process& process) {
#if BUILDFLAG(IS_MAC)
  return base::ProcessMetrics::CreateProcessMetrics(process.Handle(), nullptr);
#else
  return base::ProcessMetrics::CreateProcessMetrics(process.Handle());
#endif
}

std::optional<base::TimeDelta> ProcessorTime(base::ProcessMetrics& metrics) {
  const auto time = metrics.GetCumulativeCPUUsage();
  return time.has_value() ? std::optional(time.value()) : std::nullopt;
}

uint64_t PrivateMemory(const base::ProcessMetrics& metrics) {
  const auto memory = metrics.GetMemoryInfo();
  if (!memory.has_value()) {
    return 0;
  }
#if BUILDFLAG(IS_WIN)
  return memory->private_bytes;
#elif BUILDFLAG(IS_APPLE)
  return memory->physical_footprint_bytes;
#else
  return memory->resident_set_bytes;
#endif
}

void Add(std::vector<Measured>& processes,
         const base::Process& process,
         std::string_view kind,
         const std::string& profile = std::string()) {
  if (!process.IsValid()) {
    return;
  }
  Measured measured;
  measured.entry.Set("pid", static_cast<int>(process.Pid()));
  measured.entry.Set("kind", kind);
  if (!profile.empty()) {
    measured.entry.Set("profile", profile);
  }
  measured.metrics = MetricsOf(process);
  measured.processor_time = ProcessorTime(*measured.metrics);
  processes.push_back(std::move(measured));
}

void Finish(std::vector<Measured> processes,
            base::TimeTicks started,
            RpcReplyCallback reply) {
  const base::TimeDelta passed = base::TimeTicks::Now() - started;
  base::ListValue list;
  for (Measured& process : processes) {
    const std::optional<base::TimeDelta> now = ProcessorTime(*process.metrics);
    const double used = now && process.processor_time
                            ? (*now - *process.processor_time) / passed * 100
                            : 0;
    process.entry.Set("memory_bytes", static_cast<double>(
                                          PrivateMemory(*process.metrics)));
    process.entry.Set("cpu_percent", used);
    list.Append(std::move(process.entry));
  }
  std::move(reply).Run(base::DictValue().Set("processes", std::move(list)));
}

}  // namespace

void CollectHostStats(const ContextRegistry& contexts, RpcReplyCallback reply) {
  std::vector<Measured> processes;
  Add(processes, base::Process::Current(), "browser");
  for (content::BrowserChildProcessHostIterator it; !it.Done(); ++it) {
    Add(processes, it.GetProcess(), KindOf(it.GetData()));
  }
  for (auto it = content::RenderProcessHost::AllHostsIterator(); !it.IsAtEnd();
       it.Advance()) {
    content::RenderProcessHost* host = it.GetCurrentValue();
    if (host->IsInitializedAndNotDead()) {
      Add(processes, host->GetProcess(), "renderer",
          contexts.ProfileIdForPath(host->GetBrowserContext()->GetPath()));
    }
  }
  base::SequencedTaskRunner::GetCurrentDefault()->PostDelayedTask(
      FROM_HERE,
      base::BindOnce(&Finish, std::move(processes), base::TimeTicks::Now(),
                     std::move(reply)),
      kMeasured);
}

}  // namespace luzarix::control
