// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_PROFILE_HOST_DATA_KEY_H_
#define LUZARIX_BROWSER_PROFILE_HOST_DATA_KEY_H_

#include <array>
#include <cstdint>
#include <memory>

namespace os_crypt_async {
class KeyProvider;
}

namespace luzarix::profile {

// The data key of a host the service controls over lbc/1. An isolated host
// serves one profile (ADR 0004), so its profile's key encrypts everything the
// browser process encrypts: cookies, passwords, autofill, bookmarks' metadata.
// The key arrives with the first `contexts.open`, after Chrome has built its
// key providers, so the provider answers once the key is delivered; Chrome's
// encryptor waits for it.

// Called before the browser process builds its key providers when the host was
// started with a control channel.
void ExpectHostDataKey();
bool HostDataKeyExpected();

// The provider that answers with the delivered key (tag `l10`, precedence of
// the data key).
std::unique_ptr<os_crypt_async::KeyProvider> MakeHostDataKeyProvider();

// Delivers the key of the host's first context; later calls change nothing.
void DeliverHostDataKey(const std::array<uint8_t, 32>& key);

}  // namespace luzarix::profile

#endif  // LUZARIX_BROWSER_PROFILE_HOST_DATA_KEY_H_
