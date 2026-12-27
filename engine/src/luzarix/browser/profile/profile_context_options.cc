// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/profile/profile_context_options.h"

#include <atomic>
#include <map>

#include "base/no_destructor.h"
#include "base/synchronization/lock.h"

namespace luzarix::profile {

namespace {

constinit std::atomic<bool> g_contexts_only{false};

struct Options {
  // The folder as it was given: Chrome finds a loaded profile by it.
  base::FilePath path;
  bool restore_session;
};

struct OptionsTable {
  base::Lock lock;
  std::map<base::FilePath, Options> by_path;
};

OptionsTable& Table() {
  static base::NoDestructor<OptionsTable> table;
  return *table;
}

base::FilePath CanonicalPath(const base::FilePath& path) {
  return path.NormalizePathSeparators().StripTrailingSeparators();
}

}  // namespace

void RegisterExternalProfile(const base::FilePath& profile_path,
                             bool restore_session) {
  OptionsTable& table = Table();
  base::AutoLock guard(table.lock);
  table.by_path[CanonicalPath(profile_path)] = {profile_path, restore_session};
}

void UnregisterExternalProfile(const base::FilePath& profile_path) {
  OptionsTable& table = Table();
  base::AutoLock guard(table.lock);
  table.by_path.erase(CanonicalPath(profile_path));
}

bool IsAllowedExternalProfilePath(const base::FilePath& profile_path) {
  OptionsTable& table = Table();
  base::AutoLock guard(table.lock);
  return table.by_path.contains(CanonicalPath(profile_path));
}

void ServeContextsOnly() {
  g_contexts_only.store(true, std::memory_order_relaxed);
}

bool ServesContextsOnly() {
  return g_contexts_only.load(std::memory_order_relaxed);
}

bool IsInUse(const base::FilePath& profile_path) {
  return !ServesContextsOnly() || IsAllowedExternalProfilePath(profile_path);
}

std::optional<bool> RestoreSessionFor(const base::FilePath& profile_path) {
  OptionsTable& table = Table();
  base::AutoLock guard(table.lock);
  const auto found = table.by_path.find(CanonicalPath(profile_path));
  if (found == table.by_path.end()) {
    return std::nullopt;
  }
  return found->second.restore_session;
}

std::optional<base::FilePath> OpenedProfilePath() {
  OptionsTable& table = Table();
  base::AutoLock guard(table.lock);
  if (table.by_path.empty()) {
    return std::nullopt;
  }
  return table.by_path.begin()->second.path;
}

}  // namespace luzarix::profile
