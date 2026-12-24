// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_CONTROL_DOWNLOAD_HANDLERS_H_
#define LUZARIX_BROWSER_CONTROL_DOWNLOAD_HANDLERS_H_

#include <string_view>

#include "base/values.h"
#include "luzarix/browser/control/context_registry.h"

namespace luzarix::control {

// Whether |method| is one of `downloads.*`.
bool IsDownloadMethod(std::string_view method);

// `downloads.list` {profile}, `downloads.set_dir` {profile, path},
// `downloads.cancel` {profile, download} (lba/1).
void DispatchDownloadMethod(ContextRegistry& registry,
                            std::string_view method,
                            const base::DictValue& params,
                            RpcReplyCallback reply,
                            RpcErrorCallback fail);

}  // namespace luzarix::control

#endif  // LUZARIX_BROWSER_CONTROL_DOWNLOAD_HANDLERS_H_
