// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/hooks/profile_keys.h"

#include <algorithm>
#include <map>
#include <string_view>

#include "base/containers/span.h"
#include "base/no_destructor.h"
#include "base/strings/string_number_conversions.h"
#include "base/synchronization/lock.h"
#include "crypto/hash.h"

namespace luzarix::hooks {

namespace {

constexpr std::string_view kDeviceIdDomain = "luzarix:pref-device-id:v1";

struct KeyTable {
  base::Lock lock;
  bool expected = false;
  std::optional<ProfileDataKey> fallback_key;
  std::map<base::FilePath, ProfileDataKey> by_path;
};

KeyTable& Table() {
  static base::NoDestructor<KeyTable> table;
  return *table;
}

base::FilePath CanonicalKeyPath(const base::FilePath& path) {
  return path.NormalizePathSeparators().StripTrailingSeparators();
}

}  // namespace

void SetDefaultProfileKey(const ProfileDataKey& key) {
  KeyTable& table = Table();
  base::AutoLock guard(table.lock);
  table.fallback_key = key;
}

void SetProfileKey(const base::FilePath& profile_path,
                   const ProfileDataKey& key) {
  KeyTable& table = Table();
  base::AutoLock guard(table.lock);
  table.by_path[CanonicalKeyPath(profile_path)] = key;
}

void ClearProfileKey(const base::FilePath& profile_path) {
  KeyTable& table = Table();
  base::AutoLock guard(table.lock);
  table.by_path.erase(CanonicalKeyPath(profile_path));
}

std::optional<ProfileDataKey> ProfileKeyFor(
    const base::FilePath& profile_path) {
  KeyTable& table = Table();
  base::AutoLock guard(table.lock);
  if (!profile_path.empty()) {
    const auto found = table.by_path.find(CanonicalKeyPath(profile_path));
    if (found != table.by_path.end()) {
      return found->second;
    }
  }
  return table.fallback_key;
}

void ExpectProfileKey() {
  KeyTable& table = Table();
  base::AutoLock guard(table.lock);
  table.expected = true;
}

bool ProfileKeyExpected() {
  KeyTable& table = Table();
  base::AutoLock guard(table.lock);
  return table.expected;
}

std::vector<ProfileDataKey> ActiveProfileKeys() {
  KeyTable& table = Table();
  base::AutoLock guard(table.lock);
  std::vector<ProfileDataKey> keys;
  keys.reserve(table.by_path.size() + 1);
  for (const auto& [_, key] : table.by_path) {
    if (!std::ranges::contains(keys, key)) {
      keys.push_back(key);
    }
  }
  if (table.fallback_key && !std::ranges::contains(keys, *table.fallback_key)) {
    keys.push_back(*table.fallback_key);
  }
  return keys;
}

std::optional<std::string> PreferenceDeviceIdFor(
    const base::FilePath& profile_path) {
  const std::optional<ProfileDataKey> key = ProfileKeyFor(profile_path);
  if (!key) {
    return std::nullopt;
  }
  crypto::hash::Hasher hasher(crypto::hash::HashKind::kSha256);
  hasher.Update(base::as_byte_span(kDeviceIdDomain));
  hasher.Update(*key);
  std::array<uint8_t, crypto::hash::kSha256Size> digest = {};
  hasher.Finish(digest);
  return base::HexEncodeLower(digest);
}

}  // namespace luzarix::hooks
