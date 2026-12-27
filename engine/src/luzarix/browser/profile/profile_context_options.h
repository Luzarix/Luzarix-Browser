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

// From now on the contexts are the only profiles of this host: the service
// controls it. The host's own start profile has no device model, and neither
// would a guest or a profile made in the browser: a site would see the real
// computer. Chrome lists none of them and opens no window for them.
void ServeContextsOnly();
bool ServesContextsOnly();

// Whether somebody uses |profile_path|: a context's folder, or any profile of
// a host nobody controls.
bool IsInUse(const base::FilePath& profile_path);

std::optional<bool> RestoreSessionFor(const base::FilePath& profile_path);

// The folder of the open context, if any. Chrome's "last used profile" is this
// one: DevTools clients and Chrome's own services open tabs and contexts in
// it, never in an empty profile of the host's user data folder.
std::optional<base::FilePath> OpenedProfilePath();

}  // namespace luzarix::profile

#endif  // LUZARIX_BROWSER_PROFILE_PROFILE_CONTEXT_OPTIONS_H_
