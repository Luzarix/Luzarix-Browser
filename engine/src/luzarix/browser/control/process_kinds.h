// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_CONTROL_PROCESS_KINDS_H_
#define LUZARIX_BROWSER_CONTROL_PROCESS_KINDS_H_

#include <string_view>

namespace content {
struct ChildProcessData;
}

namespace luzarix::control {

// The `kind` of a child process that is no renderer in `host.stats` and
// `host.child_crashed`: `gpu`, `network`, `utility` or `other`.
std::string_view KindOf(const content::ChildProcessData& process);

}  // namespace luzarix::control

#endif  // LUZARIX_BROWSER_CONTROL_PROCESS_KINDS_H_
