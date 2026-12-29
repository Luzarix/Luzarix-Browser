// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_CONTROL_RPC_ERRORS_H_
#define LUZARIX_BROWSER_CONTROL_RPC_ERRORS_H_

#include <string>
#include <string_view>

#include "base/values.h"

namespace luzarix::control {

// The `error` member of an lbc/1 answer in lba/1's form (docs/reference/api.md):
// {code, message, data: {kind, retryable}}. |kind| is one of lba/1's error
// kinds (`invalid_params`, `not_found`, `not_supported`, ...); an unknown one
// is sent as `internal_error`.
base::DictValue RpcError(std::string_view kind, std::string message);

}  // namespace luzarix::control

#endif  // LUZARIX_BROWSER_CONTROL_RPC_ERRORS_H_
