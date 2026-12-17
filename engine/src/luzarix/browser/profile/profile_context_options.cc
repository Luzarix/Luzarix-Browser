// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/profile/profile_context_options.h"

#include <map>

#include "base/no_destructor.h"
#include "base/synchronization/lock.h"

namespace luzarix::profile {

namespace {

struct OptionsTable {
  base::Lock lock;
  std::map<base::FilePath, bool> restore_by_path;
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
  table.restore_by_path[CanonicalPath(profile_path)] = restore_session;
}

void UnregisterExternalProfile(const base::FilePath& profile_path) {
  OptionsTable& table = Table();
  base::AutoLock guard(table.lock);
  table.restore_by_path.erase(CanonicalPath(profile_path));
}

bool IsAllowedExternalProfilePath(const base::FilePath& profile_path) {
  OptionsTable& table = Table();
  base::AutoLock guard(table.lock);
  return table.restore_by_path.contains(CanonicalPath(profile_path));
}

bool IsExternalProfilePath(const base::FilePath& profile_path,
                           const base::FilePath& user_data_dir) {
  return CanonicalPath(profile_path).DirName() !=
             CanonicalPath(user_data_dir) &&
         IsAllowedExternalProfilePath(profile_path);
}

std::optional<bool> RestoreSessionFor(const base::FilePath& profile_path) {
  OptionsTable& table = Table();
  base::AutoLock guard(table.lock);
  const auto found = table.restore_by_path.find(CanonicalPath(profile_path));
  if (found == table.restore_by_path.end()) {
    return std::nullopt;
  }
  return found->second;
}

}  // namespace luzarix::profile
