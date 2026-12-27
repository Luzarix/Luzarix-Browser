// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_HOOKS_PROFILE_KEYS_H_
#define LUZARIX_BROWSER_HOOKS_PROFILE_KEYS_H_

#include <array>
#include <cstdint>
#include <optional>
#include <string>
#include <vector>

#include "base/files/file_path.h"

// Per-profile data keys for the layers below //chrome (tracked preferences,
// unexportable session keys): depends only on //base and //crypto (never
// mojo or content, so //components/unexportable_keys can depend on it).
namespace luzarix::hooks {

using ProfileDataKey = std::array<uint8_t, 32>;

// Sets a process-wide fallback key (development runs with LUZARIX_DATA_KEY).
void SetDefaultProfileKey(const ProfileDataKey& key);

// Registers or removes the 32-byte data key of |profile_path| (`.../Default`).
void SetProfileKey(const base::FilePath& profile_path,
                   const ProfileDataKey& key);
void ClearProfileKey(const base::FilePath& profile_path);

// The data key of |profile_path|, or the fallback key when one was set.
std::optional<ProfileDataKey> ProfileKeyFor(const base::FilePath& profile_path);

// Says before any profile exists that its key will come (a host gets it with
// `contexts.open`). Chromium asks once, for the first profile of the process,
// whether session keys can be made at all and keeps the answer.
void ExpectProfileKey();
bool ProfileKeyExpected();

// Every active data key in this host (per-profile keys first, fallback last).
std::vector<ProfileDataKey> ActiveProfileKeys();

// Deterministic device identifier for Secure Preferences MACs (Conflict 32,
// plan §4.6 row 9), derived from |profile_path|'s data key so tracked settings
// survive moving to another computer; absent leaves Chromium's machine id.
std::optional<std::string> PreferenceDeviceIdFor(
    const base::FilePath& profile_path);

}  // namespace luzarix::hooks

#endif  // LUZARIX_BROWSER_HOOKS_PROFILE_KEYS_H_
