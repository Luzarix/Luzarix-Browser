// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/control/rpc_errors.h"

#include <utility>

namespace luzarix::control {

namespace {

struct Kind {
  std::string_view name;
  int code;
};

// lba/1's kinds and codes (service/crates/contracts/lb-api/src/errors.rs).
constexpr Kind kKinds[] = {
    {"invalid_request", -32600},
    {"method_not_found", -32601},
    {"invalid_params", -32602},
    {"internal_error", -32603},
    {"invalid_state", -32001},
    {"not_supported", -32002},
    {"busy", -32003},
    {"not_found", -32004},
    {"timeout", -32006},
    {"resource", -32007},
    {"conflict", -32009},
    {"navigation_failed", -32014},
    {"not_actionable", -32015},
};

}  // namespace

base::DictValue RpcError(std::string_view kind, std::string message) {
  Kind known = {"internal_error", -32603};
  for (const Kind& candidate : kKinds) {
    if (candidate.name == kind) {
      known = candidate;
    }
  }
  const bool retryable = known.name == "busy" || known.name == "timeout";
  return base::DictValue()
      .Set("code", known.code)
      .Set("message", std::move(message))
      .Set("data", base::DictValue()
                       .Set("kind", std::string(known.name))
                       .Set("retryable", retryable));
}

}  // namespace luzarix::control
