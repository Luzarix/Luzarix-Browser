// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_PROFILE_PROFILE_CONTEXT_OPTIONS_H_
#define LUZARIX_BROWSER_PROFILE_PROFILE_CONTEXT_OPTIONS_H_

#include <optional>

#include "base/files/file_path.h"

namespace luzarix::profile {

// Registers a profile folder opened through `contexts.open` (which may live
// outside the host's own user data folder) and its `restore_session` choice.
void RegisterExternalProfile(const base::FilePath& profile_path,
                             bool restore_session);
void UnregisterExternalProfile(const base::FilePath& profile_path);

bool IsAllowedExternalProfilePath(const base::FilePath& profile_path);
std::optional<bool> RestoreSessionFor(const base::FilePath& profile_path);

}  // namespace luzarix::profile

#endif  // LUZARIX_BROWSER_PROFILE_PROFILE_CONTEXT_OPTIONS_H_
