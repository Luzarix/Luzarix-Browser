// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_CONTROL_CHILD_CRASHES_H_
#define LUZARIX_BROWSER_CONTROL_CHILD_CRASHES_H_

#include <map>

#include "base/memory/raw_ptr.h"
#include "base/memory/raw_ref.h"
#include "base/process/process_handle.h"
#include "base/scoped_multi_source_observation.h"
#include "content/public/browser/browser_child_process_observer.h"
#include "content/public/browser/render_process_host.h"
#include "content/public/browser/render_process_host_creation_observer.h"
#include "content/public/browser/render_process_host_observer.h"

namespace luzarix::control {

class ContextRegistry;

// Reports child processes that ended unexpectedly (`host.child_crashed`): a
// crash, a lack of memory, a kill from outside. A renderer names its profile
// and the pages that lost their document with it. The host creates it before
// any profile opens.
class ChildCrashes : public content::BrowserChildProcessObserver,
                     public content::RenderProcessHostCreationObserver,
                     public content::RenderProcessHostObserver {
 public:
  // |contexts| outlives this object.
  explicit ChildCrashes(const ContextRegistry& contexts);
  ChildCrashes(const ChildCrashes&) = delete;
  ChildCrashes& operator=(const ChildCrashes&) = delete;
  ~ChildCrashes() override;

 private:
  void BrowserChildProcessLaunchedAndConnected(
      const content::ChildProcessData& data,
      const base::Process& process) override;
  void BrowserChildProcessCrashed(
      const content::ChildProcessData& data,
      const content::ChildProcessTerminationInfo& info) override;
  void BrowserChildProcessKilled(
      const content::ChildProcessData& data,
      const content::ChildProcessTerminationInfo& info) override;
  void BrowserChildProcessHostDisconnected(
      const content::ChildProcessData& data) override;

  void OnRenderProcessHostCreated(content::RenderProcessHost* host) override;
  void OnRenderProcessLaunched(content::RenderProcessHost* host) override;
  void RenderProcessExited(
      content::RenderProcessHost* host,
      const content::ChildProcessTerminationInfo& info) override;
  void RenderProcessHostDestroyed(content::RenderProcessHost* host) override;

  const raw_ref<const ContextRegistry> contexts_;
  // The browser forgets a process before it tells of its end.
  std::map<content::ChildProcessId, base::ProcessId> pids_;
  std::map<raw_ptr<content::RenderProcessHost>, base::ProcessId>
      renderer_pids_;
  base::ScopedMultiSourceObservation<content::RenderProcessHost,
                                     content::RenderProcessHostObserver>
      renderers_{this};
};

}  // namespace luzarix::control

#endif  // LUZARIX_BROWSER_CONTROL_CHILD_CRASHES_H_
