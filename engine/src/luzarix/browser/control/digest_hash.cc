// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/control/digest_hash.h"

#include "base/containers/span.h"
#include "base/strings/string_number_conversions.h"
#include "crypto/hash.h"

namespace luzarix::control {

std::string Sha256OfString(std::string_view text) {
  return base::HexEncodeLower(crypto::hash::Sha256(base::as_byte_span(text)));
}

}  // namespace luzarix::control
