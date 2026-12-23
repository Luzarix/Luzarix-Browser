// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/control/control_server.h"

#include <algorithm>
#include <iterator>
#include <optional>
#include <string_view>
#include <utility>

#include "base/json/json_reader.h"
#include "base/json/json_writer.h"
#include "base/logging.h"
#include "base/process/current_process.h"
#include "base/task/sequenced_task_runner.h"
#include "base/time/time.h"
#include "base/version_info/version_info.h"
#include "chrome/browser/lifetime/application_lifetime.h"
#include "components/keep_alive_registry/keep_alive_types.h"
#include "components/keep_alive_registry/scoped_keep_alive.h"
#include "luzarix/browser/control/clipboard_handlers.h"
#include "luzarix/browser/control/data_handlers.h"
#include "luzarix/browser/control/dialog_handlers.h"
#include "luzarix/browser/control/download_handlers.h"
#include "luzarix/browser/control/element_handlers.h"
#include "luzarix/browser/control/file_chooser.h"
#include "luzarix/browser/control/frames_handlers.h"
#include "luzarix/browser/control/host_methods.h"
#include "luzarix/browser/control/input_handlers.h"
#include "luzarix/browser/control/network_log.h"
#include "luzarix/browser/control/network_rules.h"
#include "luzarix/browser/control/page_handlers.h"
#include "luzarix/browser/control/permission_handlers.h"
#include "luzarix/browser/control/pipe_client_win.h"
#include "luzarix/browser/control/rpc_errors.h"
#include "luzarix/browser/control/tracer_handlers.h"

namespace luzarix::control {

namespace {

constexpr int kHelloRequestId = 1;

// The handlers of the page-level groups of lba/1.
struct MethodGroup {
  bool (*serves)(std::string_view method);
  void (*dispatch)(ContextRegistry& registry,
                   std::string_view method,
                   const base::DictValue& params,
                   RpcReplyCallback reply,
                   RpcErrorCallback fail);
};

constexpr MethodGroup kGroups[] = {
    {&IsInputMethod, &DispatchInputMethod},
    {&IsClipboardMethod, &DispatchClipboardMethod},
    {&IsDataMethod, &DispatchDataMethod},
    {&IsDialogMethod, &DispatchDialogMethod},
    {&IsDownloadMethod, &DispatchDownloadMethod},
    {&IsPermissionMethod, &DispatchPermissionMethod},
    {&IsNetworkLogMethod, &DispatchNetworkLogMethod},
    {&IsNetworkRulesMethod, &DispatchNetworkRulesMethod},
    {&IsFramesMethod, &DispatchFramesMethod},
    {&IsElementMethod, &DispatchElementMethod},
    {&IsTracerMethod, &DispatchTracerMethod},
    {&IsPageMethod, &DispatchPageMethod},
};

// Whole numbers have no fraction: base::Value keeps counts of bytes as doubles.
std::optional<std::string> Write(const base::DictValue& message) {
  return base::WriteJsonWithOptions(
      message, base::OPTIONS_OMIT_DOUBLE_TYPE_PRESERVATION);
}

}  // namespace

// static
std::unique_ptr<ControlServer> ControlServer::Start(const std::string& channel,
                                                    const std::string& token) {
  auto server = std::unique_ptr<ControlServer>(new ControlServer());
  server->pipe_ = PipeClientWin::Connect(
      channel, base::SequencedTaskRunner::GetCurrentDefault(),
      base::BindRepeating(&ControlServer::OnLine,
                          server->weak_factory_.GetWeakPtr()),
      base::BindOnce(&ControlServer::OnChannelClosed,
                     server->weak_factory_.GetWeakPtr()));
  if (!server->pipe_) {
    chrome::ExitIgnoreUnloadHandlers();
    return nullptr;
  }
  server->SendHello(token);
  return server;
}

ControlServer::ControlServer()
    : keep_alive_(
          std::make_unique<ScopedKeepAlive>(KeepAliveOrigin::REMOTE_DEBUGGING,
                                            KeepAliveRestartOption::DISABLED)),
      contexts_(base::BindRepeating(&ControlServer::SendEvent,
                                    base::Unretained(this))) {
  FileChooser::TakeOver();
  ReportDialogs(contexts_, base::BindRepeating(&ControlServer::SendEvent,
                                               base::Unretained(this)));
}

ControlServer::~ControlServer() {
  StopReportingDialogs();
}

void ControlServer::SendHello(const std::string& token) {
  base::ListValue versions;
  versions.Append("1.0");
  base::DictValue params;
  params.Set("token", token);
  params.Set("engine_version", version_info::GetVersionNumber());
  params.Set("versions", std::move(versions));
  params.Set("capabilities", AdvertisedCapabilities());
  params.Set("pid", static_cast<int>(base::GetCurrentProcId()));
  base::DictValue msg;
  msg.Set("jsonrpc", "2.0");
  msg.Set("id", kHelloRequestId);
  msg.Set("method", "host.hello");
  msg.Set("params", std::move(params));
  if (auto json = Write(msg)) {
    pipe_->SendLine(std::move(*json));
  }
}

void ControlServer::OnLine(std::string line) {
  const std::optional<base::DictValue> msg =
      base::JSONReader::ReadDict(line, base::JSON_PARSE_RFC);
  if (!msg) {
    return;
  }
  if (!welcomed_) {
    if (msg->FindInt("id") == kHelloRequestId && msg->FindDict("result")) {
      welcomed_ = true;
      SendEvent("host.ready", base::DictValue());
    } else {
      HandleShutdown();
    }
    return;
  }
  const std::string* method = msg->FindString("method");
  const base::Value* id = msg->Find("id");
  if (!method || !id) {
    return;
  }
  static const base::DictValue kEmpty;
  const base::DictValue* params = msg->FindDict("params");
  DispatchRequest(id->Clone(), *method, params ? *params : kEmpty);
}

void ControlServer::DispatchRequest(base::Value id,
                                    const std::string& method,
                                    const base::DictValue& params) {
  auto reply = base::BindOnce(&ControlServer::SendReply,
                              weak_factory_.GetWeakPtr(), id.Clone());
  auto fail = base::BindOnce(&ControlServer::SendError,
                             weak_factory_.GetWeakPtr(), std::move(id));
  if (method == "host.stats") {
    std::move(reply).Run(CollectHostStats(contexts_));
  } else if (method == "host.log_level") {
    ApplyLogLevel(params);
    std::move(reply).Run(base::DictValue());
  } else if (method == "host.shutdown") {
    contexts_.PrepareShutdown(base::BindOnce(
        [](base::WeakPtr<ControlServer> self, RpcReplyCallback cb) {
          std::move(cb).Run(base::DictValue());
          if (self) {
            self->HandleShutdown();
          }
        },
        weak_factory_.GetWeakPtr(), std::move(reply)));
  } else if (contexts_.Dispatch(method, params, &reply, &fail)) {
    return;
  } else if (const auto* group = std::ranges::find_if(
                 kGroups,
                 [&method](const MethodGroup& g) { return g.serves(method); });
             group != std::end(kGroups)) {
    group->dispatch(contexts_, method, params, std::move(reply),
                    std::move(fail));
  } else {
    std::move(fail).Run("method_not_found", "unsupported method: " + method);
  }
}

void ControlServer::SendReply(base::Value id, base::DictValue result) {
  if (!pipe_) {
    return;
  }
  base::DictValue msg;
  msg.Set("jsonrpc", "2.0");
  msg.Set("id", std::move(id));
  msg.Set("result", std::move(result));
  if (auto json = Write(msg)) {
    pipe_->SendLine(std::move(*json));
  }
}

void ControlServer::SendError(base::Value id,
                              std::string kind,
                              std::string message) {
  if (!pipe_) {
    return;
  }
  base::DictValue msg;
  msg.Set("jsonrpc", "2.0");
  msg.Set("id", std::move(id));
  msg.Set("error", RpcError(kind, std::move(message)));
  if (auto json = Write(msg)) {
    pipe_->SendLine(std::move(*json));
  }
}

void ControlServer::SendEvent(std::string method, base::DictValue params) {
  if (!pipe_) {
    return;
  }
  base::DictValue msg;
  msg.Set("jsonrpc", "2.0");
  msg.Set("method", std::move(method));
  msg.Set("params", std::move(params));
  if (auto json = Write(msg)) {
    pipe_->SendLine(std::move(*json));
  }
}

void ControlServer::OnChannelClosed() {
  HandleShutdown();
}

void ControlServer::HandleShutdown() {
  if (shutting_down_) {
    return;
  }
  shutting_down_ = true;
  base::SequencedTaskRunner::GetCurrentDefault()->PostDelayedTask(
      FROM_HERE,
      base::BindOnce(
          [](base::WeakPtr<ControlServer> self) {
            if (self) {
              self->keep_alive_.reset();
            }
            chrome::ExitIgnoreUnloadHandlers();
          },
          weak_factory_.GetWeakPtr()),
      base::Milliseconds(25));
}

}  // namespace luzarix::control
