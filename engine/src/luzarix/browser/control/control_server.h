// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_CONTROL_CONTROL_SERVER_H_
#define LUZARIX_BROWSER_CONTROL_CONTROL_SERVER_H_

#include <memory>
#include <string>

#include "base/memory/weak_ptr.h"
#include "base/values.h"
#include "luzarix/browser/control/child_crashes.h"
#include "luzarix/browser/control/context_registry.h"

class ScopedKeepAlive;

namespace luzarix::control {

class PipeClientWin;

// Runs the engine side of an `lbc/1` control channel on the browser UI thread.
class ControlServer {
 public:
  static std::unique_ptr<ControlServer> Start(const std::string& channel,
                                              const std::string& token);

  ControlServer(const ControlServer&) = delete;
  ControlServer& operator=(const ControlServer&) = delete;
  ~ControlServer();

 private:
  ControlServer();

  void SendHello(const std::string& token);
  void OnLine(std::string line);
  void OnChannelClosed();
  void DispatchRequest(base::Value id,
                       const std::string& method,
                       const base::DictValue& params);
  void SendReply(base::Value id, base::DictValue result);
  void SendError(base::Value id, std::string kind, std::string message);
  void SendEvent(std::string method, base::DictValue params);
  void HandleShutdown();

  std::unique_ptr<ScopedKeepAlive> keep_alive_;
  std::unique_ptr<PipeClientWin> pipe_;
  ContextRegistry contexts_;
  ChildCrashes child_crashes_{contexts_};
  bool welcomed_ = false;
  bool shutting_down_ = false;
  base::WeakPtrFactory<ControlServer> weak_factory_{this};
};

}  // namespace luzarix::control

#endif  // LUZARIX_BROWSER_CONTROL_CONTROL_SERVER_H_
