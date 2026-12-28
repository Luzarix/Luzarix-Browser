// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/control/cdp_connections.h"

#include <memory>
#include <utility>

#include "base/strings/string_view_util.h"
#include "base/task/single_thread_task_runner.h"
#include "chrome/browser/ui/browser_window/public/browser_window_interface.h"
#include "chrome/browser/ui/browser_window/public/profile_browser_collection.h"
#include "chrome/browser/ui/tabs/tab_strip_model.h"
#include "content/public/browser/devtools_agent_host.h"
#include "luzarix/browser/input/window_focus.h"

namespace luzarix::control {

namespace {

constexpr char kOpen[] = "cdp.open";
constexpr char kSend[] = "cdp.send";
constexpr char kClose[] = "cdp.close";

// A client does not say in which window it acts: in the one active last.
void ActInContext(OpenContext& ctx) {
  ProfileBrowserCollection* const windows =
      ProfileBrowserCollection::GetForProfile(ctx.profile);
  if (!windows) {
    return;
  }
  windows->ForEach(
      [](BrowserWindowInterface* window) {
        if (content::WebContents* const page =
                window->GetTabStripModel()->GetActiveWebContents()) {
          input::ActInPage(page);
          input::TakePointer(page);
        }
        return false;
      },
      BrowserCollection::Order::kActivation);
}

}  // namespace

CdpConnection::CdpConnection(std::string id, RpcEventCallback emit)
    : id_(std::move(id)),
      emit_(std::move(emit)),
      browser_(content::DevToolsAgentHost::CreateForBrowser(
          nullptr,
          content::DevToolsAgentHost::CreateServerSocketCallback())) {
  browser_->AttachClient(this);
}

CdpConnection::~CdpConnection() {
  if (browser_) {
    browser_->DetachClient(this);
  }
}

void CdpConnection::Receive(std::string_view part, bool more) {
  incoming_.append(part);
  if (more) {
    return;
  }
  const std::string message = std::exchange(incoming_, std::string());
  if (browser_) {
    browser_->DispatchProtocolMessage(this, base::as_byte_span(message));
  }
}

void CdpConnection::DispatchProtocolMessage(
    content::DevToolsAgentHost* agent_host,
    base::span<const uint8_t> message) {
  emit_.Run("cdp.message", base::DictValue()
                               .Set("connection", id_)
                               .Set("message", base::as_string_view(message)));
}

void CdpConnection::AgentHostClosed(content::DevToolsAgentHost* agent_host) {
  browser_ = nullptr;
  emit_.Run("cdp.closed", base::DictValue().Set("connection", id_));
}

bool CdpConnection::AllowUnsafeOperations() {
  return true;
}

std::string CdpConnection::GetTypeForMetrics() {
  return "RemoteDebugger";
}

bool IsCdpMethod(std::string_view method) {
  return method == kOpen || method == kSend || method == kClose;
}

void DispatchCdpMethod(ContextRegistry& registry,
                       std::string_view method,
                       const base::DictValue& params,
                       RpcReplyCallback reply,
                       RpcErrorCallback fail) {
  const std::string* profile = params.FindString("profile");
  OpenContext* ctx = profile ? registry.Find(*profile) : nullptr;
  if (!ctx) {
    std::move(fail).Run("not_found", "unknown context");
    return;
  }
  const std::string* id = params.FindString("connection");
  if (!id || id->empty()) {
    std::move(fail).Run("invalid_params", "connection is missing");
    return;
  }
  const auto found = ctx->cdp.find(*id);
  if (method == kOpen) {
    if (found != ctx->cdp.end()) {
      std::move(fail).Run("invalid_state", "the connection is open already");
      return;
    }
    ctx->cdp.emplace(*id,
                     std::make_unique<CdpConnection>(*id, registry.emitter()));
  } else if (found == ctx->cdp.end()) {
    std::move(fail).Run("not_found", "unknown connection");
    return;
  } else if (method == kClose) {
    ctx->cdp.erase(found);
  } else {
    const std::string* message = params.FindString("message");
    if (!message) {
      std::move(fail).Run("invalid_params", "message is missing");
      return;
    }
    ActInContext(*ctx);
    found->second->Receive(*message, params.FindBool("more").value_or(false));
  }
  std::move(reply).Run(base::DictValue());
}

}  // namespace luzarix::control
