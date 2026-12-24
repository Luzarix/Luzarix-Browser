// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/control/host_methods.h"

#include <algorithm>
#include <climits>
#include <cstdint>
#include <string>
#include <utility>

#include "base/logging.h"
#include "base/process/process_handle.h"
#include "base/process/process_metrics.h"
#include "content/public/browser/browser_context.h"
#include "content/public/browser/render_process_host.h"
#include "luzarix/browser/control/context_registry.h"

namespace luzarix::control {

base::ListValue AdvertisedCapabilities() {
  base::ListValue list;
  for (const char* cap :
       {"offscreen_window", "input_schedule", "profile_data_key",
        "software_session_keys", "portable_preferences", "cdp", "extensions"}) {
    list.Append(cap);
  }
  return list;
}

base::DictValue CollectHostStats(const ContextRegistry& contexts) {
  base::ListValue processes;
  auto metrics = base::ProcessMetrics::CreateCurrentProcessMetrics();
  const auto memory = metrics->GetMemoryInfo();
  const uint64_t browser_mem =
      memory.has_value() ? memory->resident_set_bytes : 0;
  processes.Append(base::DictValue()
                       .Set("pid", static_cast<int>(base::GetCurrentProcId()))
                       .Set("kind", "browser")
                       .Set("memory_bytes", static_cast<int>(std::min<uint64_t>(
                                                browser_mem, INT_MAX)))
                       .Set("cpu_percent", 0.0));
  for (auto it = content::RenderProcessHost::AllHostsIterator(); !it.IsAtEnd();
       it.Advance()) {
    content::RenderProcessHost* rph = it.GetCurrentValue();
    if (!rph || !rph->IsInitializedAndNotDead()) {
      continue;
    }
    base::DictValue entry;
    entry.Set("pid", static_cast<int>(rph->GetProcess().Pid()));
    entry.Set("kind", "renderer");
    entry.Set("memory_bytes", 0);
    entry.Set("cpu_percent", 0.0);
    if (content::BrowserContext* bc = rph->GetBrowserContext()) {
      const std::string prof = contexts.ProfileIdForPath(bc->GetPath());
      if (!prof.empty()) {
        entry.Set("profile", prof);
      }
    }
    processes.Append(std::move(entry));
  }
  return base::DictValue().Set("processes", std::move(processes));
}

void ApplyLogLevel(const base::DictValue& params) {
  const std::string* category = params.FindString("category");
  const std::string* level_name = params.FindString("level");
  if (!category || !level_name || *category != "*") {
    return;
  }
  const std::string& level = *level_name;
  if (level == "off") {
    logging::SetMinLogLevel(logging::LOGGING_FATAL);
  } else if (level == "error") {
    logging::SetMinLogLevel(logging::LOGGING_ERROR);
  } else if (level == "warning") {
    logging::SetMinLogLevel(logging::LOGGING_WARNING);
  } else {
    logging::SetMinLogLevel(logging::LOGGING_INFO);
  }
}

}  // namespace luzarix::control
