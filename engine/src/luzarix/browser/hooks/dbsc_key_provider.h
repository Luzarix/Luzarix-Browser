// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_HOOKS_DBSC_KEY_PROVIDER_H_
#define LUZARIX_BROWSER_HOOKS_DBSC_KEY_PROVIDER_H_

#include <cstdint>
#include <memory>
#include <optional>
#include <vector>

#include "base/containers/span.h"
#include "crypto/unexportable_key.h"
#include "luzarix/browser/hooks/profile_keys.h"

namespace luzarix::hooks {

// Wraps and unwraps raw software DBSC key bytes under a 32-byte profile data
// key with the "l10" prefix + 12-byte nonce + AES-256-GCM ciphertext.
std::vector<uint8_t> WrapDbscKey(uint8_t kind,
                                 base::span<const uint8_t> raw_key,
                                 const ProfileDataKey& data_key);
std::optional<std::vector<uint8_t>> UnwrapDbscKey(
    uint8_t expected_kind,
    base::span<const uint8_t> wrapped,
    base::span<const ProfileDataKey> candidate_keys);

// Software-backed UnexportableKeyProvider whose wrapped keys are sealed under
// the profile's data key ("l10", Conflict 31, plan §4.6 row 3, spike A-06).
// A host has one before its first key arrives: whether session keys can be
// made must not depend on a TPM of the computer, or a profile would lose its
// bound sessions on one without. Returns nullptr when no profile data key is
// there or expected, so Chromium falls back to its own platform provider.
std::unique_ptr<crypto::UnexportableKeyProvider> MakeDbscKeyProvider();

}  // namespace luzarix::hooks

#endif  // LUZARIX_BROWSER_HOOKS_DBSC_KEY_PROVIDER_H_
