// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_CONTROL_STORAGE_COMPACT_H_
#define LUZARIX_BROWSER_CONTROL_STORAGE_COMPACT_H_

#include "luzarix/browser/control/context_registry.h"

class Profile;

namespace luzarix::control {

// `contexts.compact` of |profile|: Local Storage, the service worker
// registrations and the index of file systems are written anew without the
// records LevelDB keeps after an overwrite or a deletion, through the clean-up
// Chrome itself runs after "Clear browsing data"; nothing is cleared. Pages may
// be open: Chrome swaps a rewritten database under them. Replies
// {before_bytes, after_bytes} of these databases.
// Left alone: IndexedDB compacts each site's database after its last
// connection closes; SQLite files are compacted by the service, on the copies
// an export makes; caches belong to an exact copy.
void CompactStorage(Profile* profile, RpcReplyCallback reply);

}  // namespace luzarix::control

#endif  // LUZARIX_BROWSER_CONTROL_STORAGE_COMPACT_H_
