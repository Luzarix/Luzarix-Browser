// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_PROFILE_DATA_KEY_PROVIDER_H_
#define LUZARIX_BROWSER_PROFILE_DATA_KEY_PROVIDER_H_

#include <array>
#include <cstddef>
#include <cstdint>
#include <memory>
#include <optional>
#include <utility>
#include <vector>

#include "components/os_crypt/async/browser/key_provider.h"

namespace luzarix::profile {

// The tag of values encrypted with a profile's data key ("v10" is Chrome's
// DPAPI key, "v20" its app-bound key).
inline constexpr char kDataKeyTag[] = "l10";
// Precedence above Chrome's providers (DPAPI 10, app-bound 15): the data key
// encrypts; the others still decrypt values written before it existed.
inline constexpr size_t kDataKeyPrecedence = 20;

// The profile's data key (plan §4.4, §4.6): cookies and passwords are
// encrypted with it instead of the installation's key, so a profile moves to
// another folder, user or computer together with its key and no record is
// re-encrypted.
class DataKeyProvider : public os_crypt_async::KeyProvider {
 public:
  explicit DataKeyProvider(const std::array<uint8_t, 32>& key);
  ~DataKeyProvider() override;

  // os_crypt_async::KeyProvider:
  void GetKey(KeyCallback callback) override;
  bool UseForEncryption() override;

 private:
  const std::array<uint8_t, 32> key_;
};

// The key this browser process was given, if any. Until the control channel
// delivers it with the context (`contexts.open`), development runs pass it in
// the variable LUZARIX_DATA_KEY (64 hex digits), read once and then removed
// from the environment.
std::optional<std::array<uint8_t, 32>> DeliveredDataKey();

// Adds the data key provider to Chrome's providers when a key was delivered.
void AddDataKeyProvider(
    std::vector<
        std::pair<size_t, std::unique_ptr<os_crypt_async::KeyProvider>>>&
        providers);

}  // namespace luzarix::profile

#endif  // LUZARIX_BROWSER_PROFILE_DATA_KEY_PROVIDER_H_
