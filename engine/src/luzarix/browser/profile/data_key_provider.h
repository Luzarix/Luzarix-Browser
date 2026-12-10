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

#include "base/files/file_path.h"
#include "components/os_crypt/async/browser/key_provider.h"
#include "mojo/public/cpp/bindings/pending_remote.h"
#include "services/network/public/mojom/cookie_encryption_provider.mojom.h"

namespace os_crypt_async {
class OSCryptAsync;
}

namespace luzarix::profile {

// The tag of values encrypted with a profile's data key ("v10" is Chrome's
// DPAPI key, "v20" its app-bound key).
inline constexpr char kDataKeyTag[] = "l10";
// Precedence above Chrome's providers (DPAPI 10, app-bound 15): the data key
// encrypts; the others still decrypt values written before it existed.
inline constexpr size_t kDataKeyPrecedence = 20;

// The profile's data key (plan §4.4, §4.6): cookies, passwords and tracked
// preferences are encrypted with it instead of the installation's key, so a
// profile moves to another folder, user or computer together with its key.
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

// Development fallback key from LUZARIX_DATA_KEY (64 hex digits), read once
// and removed from the environment.
std::optional<std::array<uint8_t, 32>> DeliveredDataKey();

// Adds the process-wide data key provider when LUZARIX_DATA_KEY was delivered.
void AddDataKeyProvider(
    std::vector<
        std::pair<size_t, std::unique_ptr<os_crypt_async::KeyProvider>>>&
        providers);

// Per-profile data key registration (`contexts.open` over lbc/1): builds a
// dedicated OSCryptAsync and CookieEncryptionProviderImpl for |profile_path|
// so even a pooled host encrypts each profile with its own 32-byte key.
void RegisterProfileDataKey(const base::FilePath& profile_path,
                            const std::array<uint8_t, 32>& key);
void UnregisterProfileDataKey(const base::FilePath& profile_path);

os_crypt_async::OSCryptAsync* OSCryptFor(
    const base::FilePath& profile_path,
    os_crypt_async::OSCryptAsync* fallback);

mojo::PendingRemote<network::mojom::CookieEncryptionProvider>
BindProfileCookieEncryption(const base::FilePath& profile_path);

}  // namespace luzarix::profile

#endif  // LUZARIX_BROWSER_PROFILE_DATA_KEY_PROVIDER_H_
