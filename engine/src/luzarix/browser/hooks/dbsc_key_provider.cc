// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/hooks/dbsc_key_provider.h"

#include <array>
#include <string_view>
#include <utility>

#include "base/notreached.h"
#include "build/build_config.h"
#include "crypto/aead.h"
#include "crypto/random.h"

namespace luzarix::hooks {

namespace {

constexpr std::array<uint8_t, 3> kTag = {'l', '1', '0'};
constexpr std::string_view kAssociatedData = "luzarix:dbsc-key:v1";
constexpr size_t kNonceBytes = 12;
constexpr uint8_t kSigningKind = 0x01;
constexpr uint8_t kAttestationKind = 0x02;

template <typename BaseKey>
class SealedSoftwareKey : public BaseKey {
 public:
  SealedSoftwareKey(std::unique_ptr<BaseKey> inner,
                    std::vector<uint8_t> wrapped)
      : inner_(std::move(inner)), wrapped_(std::move(wrapped)) {}

  crypto::sign::SignatureKind Algorithm() const override {
    return inner_->Algorithm();
  }
  std::vector<uint8_t> GetSubjectPublicKeyInfo() const override {
    return inner_->GetSubjectPublicKeyInfo();
  }
  std::vector<uint8_t> GetWrappedKey() const override { return wrapped_; }
  bool IsHardwareBacked() const override { return false; }

#if BUILDFLAG(IS_APPLE)
  SecKeyRef GetSecKeyRef() const override { NOTREACHED(); }
#elif BUILDFLAG(IS_WIN)
  NCRYPT_KEY_HANDLE GetNCryptKeyHandle() const override { NOTREACHED(); }
  bool SupportsTls13() override { return inner_->SupportsTls13(); }
#endif

  std::optional<std::vector<uint8_t>> SignSlowly(
      base::span<const uint8_t> data) override {
    return inner_->SignSlowly(data);
  }

 protected:
  BaseKey& inner() const { return *inner_; }

 private:
  std::unique_ptr<BaseKey> inner_;
  std::vector<uint8_t> wrapped_;
};

class SealedAttestationKey
    : public SealedSoftwareKey<crypto::UnexportableAttestationKey> {
 public:
  using SealedSoftwareKey<
      crypto::UnexportableAttestationKey>::SealedSoftwareKey;

  std::optional<crypto::AttestationStatement> CertifySlowly(
      const crypto::UnexportableSigningKey& signing_key,
      base::span<const uint8_t> challenge) override {
    return inner().CertifySlowly(signing_key, challenge);
  }
};

class SealedDbscProvider : public crypto::UnexportableKeyProvider {
 public:
  SealedDbscProvider()
      : inner_(crypto::GetSoftwareUnsecureUnexportableKeyProvider()) {}

  std::optional<crypto::sign::SignatureKind> SelectAlgorithm(
      base::span<const crypto::sign::SignatureKind> algorithms) override {
    return inner_->SelectAlgorithm(algorithms);
  }

  std::unique_ptr<crypto::UnexportableSigningKey> GenerateSigningKeySlowly(
      base::span<const crypto::sign::SignatureKind> algorithms) override {
    const std::vector<ProfileDataKey> keys = ActiveProfileKeys();
    auto key = inner_->GenerateSigningKeySlowly(algorithms);
    if (keys.empty() || !key) {
      return nullptr;
    }
    std::vector<uint8_t> wrapped =
        WrapDbscKey(kSigningKind, key->GetWrappedKey(), keys.front());
    return std::make_unique<SealedSoftwareKey<crypto::UnexportableSigningKey>>(
        std::move(key), std::move(wrapped));
  }

  std::unique_ptr<crypto::UnexportableSigningKey> FromWrappedSigningKeySlowly(
      base::span<const uint8_t> wrapped_key) override {
    const std::vector<ProfileDataKey> keys = ActiveProfileKeys();
    const auto raw = UnwrapDbscKey(kSigningKind, wrapped_key, keys);
    if (!raw) {
      return nullptr;
    }
    auto key = inner_->FromWrappedSigningKeySlowly(*raw);
    if (!key) {
      return nullptr;
    }
    return std::make_unique<SealedSoftwareKey<crypto::UnexportableSigningKey>>(
        std::move(key),
        std::vector<uint8_t>(wrapped_key.begin(), wrapped_key.end()));
  }

  std::unique_ptr<crypto::UnexportableAttestationKey>
  GenerateAttestationKeySlowly(
      base::span<const crypto::sign::SignatureKind> algorithms) override {
    const std::vector<ProfileDataKey> keys = ActiveProfileKeys();
    auto key = inner_->GenerateAttestationKeySlowly(algorithms);
    if (keys.empty() || !key) {
      return nullptr;
    }
    std::vector<uint8_t> wrapped =
        WrapDbscKey(kAttestationKind, key->GetWrappedKey(), keys.front());
    return std::make_unique<SealedAttestationKey>(std::move(key),
                                                  std::move(wrapped));
  }

  std::unique_ptr<crypto::UnexportableAttestationKey>
  FromWrappedAttestationKeySlowly(
      base::span<const uint8_t> wrapped_key) override {
    const std::vector<ProfileDataKey> keys = ActiveProfileKeys();
    const auto raw = UnwrapDbscKey(kAttestationKind, wrapped_key, keys);
    if (!raw) {
      return nullptr;
    }
    auto key = inner_->FromWrappedAttestationKeySlowly(*raw);
    if (!key) {
      return nullptr;
    }
    return std::make_unique<SealedAttestationKey>(
        std::move(key),
        std::vector<uint8_t>(wrapped_key.begin(), wrapped_key.end()));
  }

  crypto::StatefulUnexportableKeyProvider* AsStatefulUnexportableKeyProvider()
      override {
    return nullptr;
  }

 private:
  std::unique_ptr<crypto::UnexportableKeyProvider> inner_;
};

}  // namespace

std::vector<uint8_t> WrapDbscKey(uint8_t kind,
                                 base::span<const uint8_t> raw_key,
                                 const ProfileDataKey& data_key) {
  std::array<uint8_t, kNonceBytes> nonce = {};
  crypto::RandBytes(nonce);
  std::vector<uint8_t> plaintext;
  plaintext.reserve(1 + raw_key.size());
  plaintext.push_back(kind);
  plaintext.insert(plaintext.end(), raw_key.begin(), raw_key.end());
  const std::vector<uint8_t> sealed =
      crypto::aead::Seal(crypto::aead::AES_256_GCM, data_key, plaintext, nonce,
                         base::as_byte_span(kAssociatedData));
  std::vector<uint8_t> out;
  out.reserve(kTag.size() + nonce.size() + sealed.size());
  out.insert(out.end(), kTag.begin(), kTag.end());
  out.insert(out.end(), nonce.begin(), nonce.end());
  out.insert(out.end(), sealed.begin(), sealed.end());
  return out;
}

std::optional<std::vector<uint8_t>> UnwrapDbscKey(
    uint8_t expected_kind,
    base::span<const uint8_t> wrapped,
    base::span<const ProfileDataKey> candidate_keys) {
  if (wrapped.size() <= kTag.size() + kNonceBytes ||
      wrapped.first<3>() != base::span(kTag)) {
    return std::nullopt;
  }
  const base::span<const uint8_t> nonce =
      wrapped.subspan(kTag.size(), kNonceBytes);
  const base::span<const uint8_t> ciphertext =
      wrapped.subspan(kTag.size() + kNonceBytes);
  for (const ProfileDataKey& key : candidate_keys) {
    const auto opened =
        crypto::aead::Open(crypto::aead::AES_256_GCM, key, ciphertext, nonce,
                           base::as_byte_span(kAssociatedData));
    if (opened && !opened->empty() && (*opened)[0] == expected_kind) {
      return std::vector<uint8_t>(opened->begin() + 1, opened->end());
    }
  }
  return std::nullopt;
}

std::unique_ptr<crypto::UnexportableKeyProvider> MakeDbscKeyProvider() {
  if (!ProfileKeyExpected() && ActiveProfileKeys().empty()) {
    return nullptr;
  }
  return std::make_unique<SealedDbscProvider>();
}

}  // namespace luzarix::hooks
