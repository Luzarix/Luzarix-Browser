// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_CONTROL_DIGEST_HASH_H_
#define LUZARIX_BROWSER_CONTROL_DIGEST_HASH_H_

#include <string>
#include <string_view>

namespace luzarix::control {

// SHA-256 as the continuity digest writes it: 64 lowercase hex digits.
std::string Sha256OfString(std::string_view text);

}  // namespace luzarix::control

#endif  // LUZARIX_BROWSER_CONTROL_DIGEST_HASH_H_
