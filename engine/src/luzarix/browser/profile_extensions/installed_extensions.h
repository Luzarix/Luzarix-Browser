// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_PROFILE_EXTENSIONS_INSTALLED_EXTENSIONS_H_
#define LUZARIX_BROWSER_PROFILE_EXTENSIONS_INSTALLED_EXTENSIONS_H_

#include <optional>
#include <string>
#include <vector>

#include "base/functional/callback_forward.h"
#include "base/values.h"

class Profile;

namespace luzarix::profile_extensions {

// The extensions of |profile| as `extensions.list` tells them ({id, name,
// version, enabled, pinned, folder}), without the browser's own.
base::ListValue ListExtensions(Profile& profile);

// One of them; nullopt when |profile| has no such extension.
std::optional<base::DictValue> DescribeExtension(Profile& profile,
                                                 const std::string& id);

// Ids of the extensions that are on, sorted.
std::vector<std::string> EnabledExtensions(Profile& profile);

// Switches an extension on or off as the user does on chrome://extensions.
// Switching on also grants what a new version asked for.
void SwitchExtension(Profile& profile, const std::string& id, bool on);

// Makes |on| the extensions that are on: switches every other one off, and
// those on that only the user had switched off. Called right after |profile|
// was loaded, before any extension code runs.
void SwitchToExactly(Profile& profile, const std::vector<std::string>& on);

// Puts the extension's button on the toolbar or takes it off.
void PinExtension(Profile& profile, const std::string& id, bool pinned);

// Removes an extension with its data; false when |profile| has none of |id|.
// The page an extension wants opened after its removal does not open. |done|
// runs when the data are gone.
bool RemoveExtension(Profile& profile,
                     const std::string& id,
                     base::OnceClosure done);

}  // namespace luzarix::profile_extensions

#endif  // LUZARIX_BROWSER_PROFILE_EXTENSIONS_INSTALLED_EXTENSIONS_H_
