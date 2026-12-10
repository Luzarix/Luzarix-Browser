// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/profile/data_key_provider.h"

#include <map>
#include <string>

#include "base/environment.h"
#include "base/logging.h"
#include "base/no_destructor.h"
#include "base/strings/string_number_conversions.h"
#include "components/os_crypt/async/browser/os_crypt_async.h"
#include "components/os_crypt/async/common/algorithm.mojom.h"
#include "components/os_crypt/async/common/encryptor.h"
#include "luzarix/browser/hooks/profile_keys.h"
#include "luzarix/browser/profile/host_data_key.h"
#include "services/network/public/cpp/cookie_encryption_provider_impl.h"

namespace luzarix::profile {

namespace {

constexpr char kDataKeyVariable[] = "LUZARIX_DATA_KEY";

struct ProfileCryptEntry {
  std::array<uint8_t, 32> key = {};
  std::unique_ptr<os_crypt_async::OSCryptAsync> os_crypt;
  std::unique_ptr<CookieEncryptionProviderImpl> cookie_provider;
};

std::map<base::FilePath, ProfileCryptEntry>& CryptEntries() {
  static base::NoDestructor<std::map<base::FilePath, ProfileCryptEntry>> map;
  return *map;
}

base::FilePath CanonicalPath(const base::FilePath& path) {
  return path.NormalizePathSeparators().StripTrailingSeparators();
}

std::optional<std::array<uint8_t, 32>> ReadDataKeyOnce() {
#if defined(OFFICIAL_BUILD)
  return std::nullopt;
#else
  std::unique_ptr<base::Environment> environment = base::Environment::Create();
  const std::optional<std::string> hex = environment->GetVar(kDataKeyVariable);
  if (!hex) {
    return std::nullopt;
  }
  environment->UnSetVar(kDataKeyVariable);
  std::array<uint8_t, 32> key = {};
  if (!base::HexStringToSpan(*hex, key)) {
    LOG(ERROR) << "luzarix: " << kDataKeyVariable << " is not 64 hex digits";
    return std::nullopt;
  }
  hooks::SetDefaultProfileKey(key);
  return key;
#endif
}

}  // namespace

DataKeyProvider::DataKeyProvider(const std::array<uint8_t, 32>& key)
    : key_(key) {}

DataKeyProvider::~DataKeyProvider() = default;

void DataKeyProvider::GetKey(KeyCallback callback) {
  std::move(callback).Run(
      kDataKeyTag, os_crypt_async::Encryptor::Key(
                       key_, os_crypt_async::mojom::Algorithm::kAES256GCM));
}

bool DataKeyProvider::UseForEncryption() {
  return true;
}

std::optional<std::array<uint8_t, 32>> DeliveredDataKey() {
  static const std::optional<std::array<uint8_t, 32>> key = ReadDataKeyOnce();
  return key;
}

void AddDataKeyProvider(
    std::vector<
        std::pair<size_t, std::unique_ptr<os_crypt_async::KeyProvider>>>&
        providers) {
  if (const std::optional<std::array<uint8_t, 32>> key = DeliveredDataKey()) {
    providers.emplace_back(kDataKeyPrecedence,
                           std::make_unique<DataKeyProvider>(*key));
  } else if (HostDataKeyExpected()) {
    providers.emplace_back(kDataKeyPrecedence, MakeHostDataKeyProvider());
  }
}

void RegisterProfileDataKey(const base::FilePath& profile_path,
                            const std::array<uint8_t, 32>& key) {
  const base::FilePath canonical = CanonicalPath(profile_path);
  hooks::SetProfileKey(canonical, key);
  // A context opened again keeps its encryptor: the network context of its
  // earlier opening may still hold a remote to it.
  if (const auto found = CryptEntries().find(canonical);
      found != CryptEntries().end() && found->second.key == key) {
    return;
  }
  std::vector<std::pair<size_t, std::unique_ptr<os_crypt_async::KeyProvider>>>
      providers;
  providers.emplace_back(kDataKeyPrecedence,
                         std::make_unique<DataKeyProvider>(key));
  ProfileCryptEntry entry;
  entry.key = key;
  entry.os_crypt =
      std::make_unique<os_crypt_async::OSCryptAsync>(std::move(providers));
  entry.cookie_provider =
      std::make_unique<CookieEncryptionProviderImpl>(entry.os_crypt.get());
  CryptEntries()[canonical] = std::move(entry);
}

void UnregisterProfileDataKey(const base::FilePath& profile_path) {
  const base::FilePath canonical = CanonicalPath(profile_path);
  hooks::ClearProfileKey(canonical);
}

os_crypt_async::OSCryptAsync* OSCryptFor(
    const base::FilePath& profile_path,
    os_crypt_async::OSCryptAsync* fallback) {
  auto& entries = CryptEntries();
  const auto found = entries.find(CanonicalPath(profile_path));
  return found != entries.end() ? found->second.os_crypt.get() : fallback;
}

mojo::PendingRemote<network::mojom::CookieEncryptionProvider>
BindProfileCookieEncryption(const base::FilePath& profile_path) {
  auto& entries = CryptEntries();
  const auto found = entries.find(CanonicalPath(profile_path));
  if (found == entries.end()) {
    return mojo::NullRemote();
  }
  return found->second.cookie_provider->BindNewRemote();
}

}  // namespace luzarix::profile
