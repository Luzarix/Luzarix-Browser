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

// True for a registered profile folder outside |user_data_dir|: Chrome's
// profile attributes storage, which keys its entries by the folder's name
// inside the user data folder, must not list it.
bool IsExternalProfilePath(const base::FilePath& profile_path,
                           const base::FilePath& user_data_dir);
std::optional<bool> RestoreSessionFor(const base::FilePath& profile_path);

// The folder of the open context, if any. Chrome's "last used profile" is this
// one: DevTools clients and Chrome's own services open tabs and contexts in
// it, never in an empty profile of the host's user data folder.
std::optional<base::FilePath> OpenedProfilePath();

}  // namespace luzarix::profile

#endif  // LUZARIX_BROWSER_PROFILE_PROFILE_CONTEXT_OPTIONS_H_
