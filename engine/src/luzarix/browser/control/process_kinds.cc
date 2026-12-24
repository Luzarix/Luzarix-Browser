// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/control/process_kinds.h"

#include "content/public/browser/child_process_data.h"
#include "content/public/common/process_type.h"
#include "services/network/public/mojom/network_service.mojom.h"

namespace luzarix::control {

std::string_view KindOf(const content::ChildProcessData& process) {
  if (process.process_type == content::PROCESS_TYPE_GPU) {
    return "gpu";
  }
  if (process.process_type != content::PROCESS_TYPE_UTILITY) {
    return "other";
  }
  return process.metrics_name == network::mojom::NetworkService::Name_
             ? "network"
             : "utility";
}

}  // namespace luzarix::control
