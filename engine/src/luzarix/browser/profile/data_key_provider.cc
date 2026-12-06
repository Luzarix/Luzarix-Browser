// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/profile/data_key_provider.h"

#include <string>

#include "base/environment.h"
#include "base/logging.h"
#include "base/strings/string_number_conversions.h"
#include "components/os_crypt/async/common/algorithm.mojom.h"
#include "components/os_crypt/async/common/encryptor.h"

namespace luzarix::profile {

namespace {

constexpr char kDataKeyVariable[] = "LUZARIX_DATA_KEY";

std::optional<std::array<uint8_t, 32>> ReadDataKeyOnce() {
  std::unique_ptr<base::Environment> environment = base::Environment::Create();
  const std::optional<std::string> hex = environment->GetVar(kDataKeyVariable);
  if (!hex) {
    return std::nullopt;
  }
  // Children started from now on do not inherit it.
  environment->UnSetVar(kDataKeyVariable);
  std::array<uint8_t, 32> key = {};
  if (!base::HexStringToSpan(*hex, key)) {
    LOG(ERROR) << "luzarix: " << kDataKeyVariable << " is not 64 hex digits";
    return std::nullopt;
  }
  return key;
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
  }
}

}  // namespace luzarix::profile
