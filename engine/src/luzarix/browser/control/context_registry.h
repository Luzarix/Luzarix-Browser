// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_CONTROL_CONTEXT_REGISTRY_H_
#define LUZARIX_BROWSER_CONTROL_CONTEXT_REGISTRY_H_

#include <map>
#include <memory>
#include <optional>
#include <string>
#include <string_view>
#include <vector>

#include "base/files/file_path.h"
#include "base/functional/callback.h"
#include "base/memory/raw_ptr.h"
#include "base/memory/ref_counted.h"
#include "base/memory/weak_ptr.h"
#include "base/values.h"
#include "luzarix/browser/control/open_request.h"
#include "luzarix/browser/control/pointer_events.h"

class BrowserWindowInterface;
class Profile;
class ScopedProfileKeepAlive;

namespace content {
class WebContents;
}

namespace luzarix::profile_extensions {
class ExtensionWatcher;
}

namespace luzarix::control {

class ClosedWindowsWatcher;
class CdpConnection;
class ContextDownloads;
class FramesDelivery;
class PageEvents;
class TracerWatch;
class WorkerRequests;

using RpcReplyCallback = base::OnceCallback<void(base::DictValue)>;
using RpcErrorCallback =
    base::OnceCallback<void(std::string kind, std::string message)>;
using RpcEventCallback =
    base::RepeatingCallback<void(std::string method, base::DictValue params)>;

struct OpenContext {
  OpenContext();
  ~OpenContext();
  OpenContext(const OpenContext&) = delete;
  OpenContext& operator=(const OpenContext&) = delete;

  std::string profile_id;
  base::FilePath profile_path;
  raw_ptr<Profile> profile = nullptr;
  std::unique_ptr<ScopedProfileKeepAlive> keep_alive;
  base::ListValue catalog_refs;
  bool restore_session = true;
  int next_page_seq = 1;
  scoped_refptr<Pointer> pointer = base::MakeRefCounted<Pointer>();
  // Revision of the last tracer snapshot of each page.
  std::map<std::string, uint64_t> tracer_revisions;
  // Open `tracer.watch`es by the id of their page, then by their own (`w1`).
  int next_watch_seq = 1;
  std::map<std::string, std::map<std::string, std::unique_ptr<TracerWatch>>>
      watches;
  // Open `frames.open` deliveries by id (`fr-1`, ...).
  int next_frames_seq = 1;
  std::map<std::string, std::unique_ptr<FramesDelivery>> frames;
  // The open pages of all its windows by id; |events| keeps them current.
  std::map<std::string, raw_ptr<content::WebContents>> pages;
  std::unique_ptr<PageEvents> events;
  std::unique_ptr<ContextDownloads> downloads;
  // Sends `extensions.changed`.
  std::unique_ptr<profile_extensions::ExtensionWatcher> extension_watcher;
  // Open DevTools connections (`cdp.open`) by the id the service gave them.
  std::map<std::string, std::unique_ptr<CdpConnection>> cdp;
  // `network.request` is on, for URLs containing this text.
  std::optional<std::string> network_log;
  // Hears of the requests of shared and service workers while it is on.
  std::unique_ptr<WorkerRequests> worker_requests;
};

// Manages open `lbc/1` browser contexts (`contexts.open / close / flush /
// compact`) and maps each context's tabs to stable `p1`, `p2`, ... page ids.
class ContextRegistry {
 public:
  explicit ContextRegistry(RpcEventCallback emit_event);
  ~ContextRegistry();

  // Serves `contexts.*`; returns false, leaving the callbacks untouched, for
  // the methods of other groups.
  bool Dispatch(std::string_view method,
                const base::DictValue& params,
                RpcReplyCallback* reply,
                RpcErrorCallback* fail);

  void Open(const base::DictValue& params,
            RpcReplyCallback reply,
            RpcErrorCallback fail);
  void Close(const base::DictValue& params,
             RpcReplyCallback reply,
             RpcErrorCallback fail);
  void Flush(const base::DictValue& params,
             RpcReplyCallback reply,
             RpcErrorCallback fail);
  void Compact(const base::DictValue& params,
               RpcReplyCallback reply,
               RpcErrorCallback fail);
  void Digest(const base::DictValue& params,
              RpcReplyCallback reply,
              RpcErrorCallback fail);
  void PrepareShutdown(base::OnceClosure done);

  OpenContext* Find(const std::string& profile_id) const;
  // The channel's event sender (lbc/1 events of contexts and their pages).
  const RpcEventCallback& emitter() const { return emit_event_; }
  std::string ProfileIdForPath(const base::FilePath& profile_path) const;
  std::string EnsurePageId(OpenContext& ctx, content::WebContents* contents);
  base::DictValue BuildPageInfo(OpenContext& ctx,
                                content::WebContents* contents,
                                bool active);

 private:
  void OnProfileLoaded(OpenRequest request,
                       RpcReplyCallback reply,
                       RpcErrorCallback fail,
                       Profile* profile);
  // The last steps of an open context: its extensions, then its tabs, then the
  // answer.
  void PrepareContext(OpenContext& ctx,
                      OpenRequest request,
                      RpcReplyCallback reply,
                      RpcErrorCallback fail);
  void OnExtensionsPrepared(const std::string& profile_id,
                            std::vector<std::string> enabled,
                            const std::vector<std::string>& start_urls,
                            RpcReplyCallback reply,
                            RpcErrorCallback fail,
                            std::vector<std::string> problems);
  void EmitExtensions(const std::string& profile_id,
                      std::vector<std::string> enabled);
  // The first start page is seen, the others wait, as in Chrome.
  void LaunchContextTabs(OpenContext& ctx,
                         const std::vector<std::string>& start_urls);
  void FlushProfileState(Profile* profile, base::OnceClosure done);
  // The user closed the last window of |profile| (visible hosts only).
  void OnLastWindowClosed(Profile* profile);

  RpcEventCallback emit_event_;
  std::map<std::string, std::unique_ptr<OpenContext>> contexts_;
  std::unique_ptr<ClosedWindowsWatcher> closed_windows_;
  // Set by PrepareShutdown(): windows closed from then on are the host's.
  bool shutting_down_ = false;
  base::WeakPtrFactory<ContextRegistry> weak_factory_{this};
};

}  // namespace luzarix::control

#endif  // LUZARIX_BROWSER_CONTROL_CONTEXT_REGISTRY_H_
