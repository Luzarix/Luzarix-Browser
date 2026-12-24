// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/control/child_crashes.h"

#include <string>
#include <string_view>
#include <utility>

#include "base/process/kill.h"
#include "base/process/process.h"
#include "base/values.h"
#include "content/public/browser/browser_context.h"
#include "content/public/browser/child_process_data.h"
#include "content/public/browser/child_process_termination_info.h"
#include "content/public/browser/render_frame_host.h"
#include "content/public/browser/web_contents.h"
#include "luzarix/browser/control/context_registry.h"
#include "luzarix/browser/control/process_kinds.h"

namespace luzarix::control {

namespace {

base::DictValue Crash(base::ProcessId pid,
                      std::string_view kind,
                      const content::ChildProcessTerminationInfo& info) {
  return base::DictValue()
      .Set("pid", static_cast<int>(pid))
      .Set("kind", kind)
      .Set("exit_code", info.exit_code);
}

// The open pages whose document lived in |host|.
base::ListValue PagesOf(const OpenContext& context,
                        content::RenderProcessHost* host) {
  base::ListValue pages;
  for (const auto& [id, page] : context.pages) {
    if (page->GetPrimaryMainFrame()->GetProcess() == host) {
      pages.Append(id);
    }
  }
  return pages;
}

}  // namespace

ChildCrashes::ChildCrashes(const ContextRegistry& contexts)
    : contexts_(contexts) {
  content::BrowserChildProcessObserver::Add(this);
}

ChildCrashes::~ChildCrashes() {
  content::BrowserChildProcessObserver::Remove(this);
}

void ChildCrashes::BrowserChildProcessLaunchedAndConnected(
    const content::ChildProcessData& data,
    const base::Process& process) {
  pids_[data.GetChildProcessId()] = process.Pid();
}

void ChildCrashes::BrowserChildProcessCrashed(
    const content::ChildProcessData& data,
    const content::ChildProcessTerminationInfo& info) {
  contexts_->emitter().Run(
      "host.child_crashed",
      Crash(pids_[data.GetChildProcessId()], KindOf(data), info));
}

void ChildCrashes::BrowserChildProcessKilled(
    const content::ChildProcessData& data,
    const content::ChildProcessTerminationInfo& info) {
  BrowserChildProcessCrashed(data, info);
}

void ChildCrashes::BrowserChildProcessHostDisconnected(
    const content::ChildProcessData& data) {
  pids_.erase(data.GetChildProcessId());
}

void ChildCrashes::OnRenderProcessHostCreated(
    content::RenderProcessHost* host) {
  // The same host starts anew after a crash.
  if (!renderers_.IsObservingSource(host)) {
    renderers_.AddObservation(host);
  }
}

void ChildCrashes::OnRenderProcessLaunched(content::RenderProcessHost* host) {
  renderer_pids_[host] = host->GetProcess().Pid();
}

void ChildCrashes::RenderProcessExited(
    content::RenderProcessHost* host,
    const content::ChildProcessTerminationInfo& info) {
  if (info.status == base::TERMINATION_STATUS_NORMAL_TERMINATION ||
      info.status == base::TERMINATION_STATUS_STILL_RUNNING) {
    return;
  }
  base::DictValue crash = Crash(renderer_pids_[host], "renderer", info);
  const std::string profile =
      contexts_->ProfileIdForPath(host->GetBrowserContext()->GetPath());
  if (const OpenContext* context = contexts_->Find(profile)) {
    crash.Set("profile", profile);
    crash.Set("pages", PagesOf(*context, host));
  }
  contexts_->emitter().Run("host.child_crashed", std::move(crash));
}

void ChildCrashes::RenderProcessHostDestroyed(
    content::RenderProcessHost* host) {
  renderer_pids_.erase(host);
  renderers_.RemoveObservation(host);
}

}  // namespace luzarix::control
