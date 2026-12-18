// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/control/control_endpoint.h"

#include <memory>
#include <optional>
#include <string>
#include <utility>

#include "base/command_line.h"
#include "base/environment.h"
#include "base/no_destructor.h"
#include "luzarix/browser/control/control_server.h"
#include "luzarix/browser/profile/host_data_key.h"

namespace luzarix::control {

namespace {

constexpr char kChannelVariable[] = "LUZARIX_BROWSER_CONTROL_CHANNEL";
constexpr char kTokenVariable[] = "LUZARIX_BROWSER_CONTROL_TOKEN";
constexpr char kNoStartupWindowSwitch[] = "no-startup-window";

struct Handover {
  std::string channel;
  std::string token;
  std::unique_ptr<ControlServer> server;
};

Handover& State() {
  static base::NoDestructor<Handover> state;
  return *state;
}

}  // namespace

void TakeControlEnvironment() {
  std::unique_ptr<base::Environment> env = base::Environment::Create();
  const std::optional<std::string> channel = env->GetVar(kChannelVariable);
  const std::optional<std::string> token = env->GetVar(kTokenVariable);
  if (channel) {
    env->UnSetVar(kChannelVariable);
  }
  if (token) {
    env->UnSetVar(kTokenVariable);
  }
  if (!channel || channel->empty() || !token || token->empty()) {
    return;
  }
  Handover& state = State();
  state.channel = *channel;
  state.token = *token;
  profile::ExpectHostDataKey();
  base::CommandLine* cmd = base::CommandLine::ForCurrentProcess();
  if (!cmd->HasSwitch(kNoStartupWindowSwitch)) {
    cmd->AppendSwitch(kNoStartupWindowSwitch);
  }
}

bool IsControlledHost() {
  return !State().channel.empty();
}

void StartControlEndpoint() {
  Handover& state = State();
  if (state.channel.empty() || state.server) {
    return;
  }
  state.server = ControlServer::Start(state.channel, state.token);
  state.token.clear();
}

}  // namespace luzarix::control
