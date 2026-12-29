// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_PROFILE_EXTENSIONS_EXTENSION_CHANGES_H_
#define LUZARIX_BROWSER_PROFILE_EXTENSIONS_EXTENSION_CHANGES_H_

#include <string>
#include <vector>

#include "base/functional/callback_forward.h"
#include "base/values.h"
#include "luzarix/browser/profile_extensions/package_install.h"

class Profile;

namespace luzarix::profile_extensions {

// What `contexts.open` says about extensions (docs/reference/control.md,
// "Extensions").
struct ExtensionSettings {
  ExtensionSettings();
  ~ExtensionSettings();
  ExtensionSettings(ExtensionSettings&&);
  ExtensionSettings& operator=(ExtensionSettings&&);

  bool HasChanges() const;

  // `settings.extensions`: the ones that are on.
  std::vector<std::string> enabled;
  // `settings.extension_changes`: what was changed while the profile was
  // closed.
  std::vector<std::string> remove;
  std::vector<Package> install;
  std::vector<std::string> pin;
  std::vector<std::string> unpin;
};

// Reads them from the `settings` of `contexts.open`; malformed parts are left
// out.
ExtensionSettings ParseExtensionSettings(const base::DictValue& settings);

// Brings the extensions of a profile that was just loaded into the state
// |settings| describes. What is to be off is off when this returns; |done| runs
// after the changes, at once when there are none, with a text for every package
// that could not be installed.
void PrepareExtensions(Profile& profile,
                       ExtensionSettings settings,
                       base::OnceCallback<void(std::vector<std::string>)> done);

}  // namespace luzarix::profile_extensions

#endif  // LUZARIX_BROWSER_PROFILE_EXTENSIONS_EXTENSION_CHANGES_H_
