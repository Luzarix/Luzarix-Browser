// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_CONTROL_CONNECTION_MEMORY_H_
#define LUZARIX_BROWSER_CONTROL_CONNECTION_MEMORY_H_

#include "base/values.h"

namespace base {
class FilePath;
}

namespace luzarix::control {

// What a profile remembers of the connections to sites, as its files in
// |network_folder| hold it: strict transport security (HSTS) entries and
// alternative services (Alt-Svc). One {kind, id, expires_minute} each, sorted;
// |id| is a hash, so no host is named. The files are what a transfer carries;
// Chrome writes them within a minute of a change. Blocking.
base::ListValue ConnectionMemoryOf(const base::FilePath& network_folder);

}  // namespace luzarix::control

#endif  // LUZARIX_BROWSER_CONTROL_CONNECTION_MEMORY_H_
