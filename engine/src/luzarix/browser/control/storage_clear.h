// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_CONTROL_STORAGE_CLEAR_H_
#define LUZARIX_BROWSER_CONTROL_STORAGE_CLEAR_H_

#include "base/values.h"
#include "luzarix/browser/control/context_registry.h"

class Profile;

namespace luzarix::control {

// `storage.clear` {types, origins?} of |profile| through Chrome's browsing
// data remover: `cookies`, `local_storage` and `session_storage` (Chrome
// clears them together), `indexed_db`, `cache_storage`, `service_workers`,
// `file_systems`, `http_cache`, `history`. With |origins|, storage of those
// origins and the cookies, cache and history of their registrable domains.
// Replies {count} (the kinds cleared).
void ClearStorage(Profile* profile,
                  const base::DictValue& params,
                  RpcReplyCallback reply,
                  RpcErrorCallback fail);

}  // namespace luzarix::control

#endif  // LUZARIX_BROWSER_CONTROL_STORAGE_CLEAR_H_
