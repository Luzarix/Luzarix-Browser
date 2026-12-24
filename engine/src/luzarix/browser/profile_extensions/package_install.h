// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_PROFILE_EXTENSIONS_PACKAGE_INSTALL_H_
#define LUZARIX_BROWSER_PROFILE_EXTENSIONS_PACKAGE_INSTALL_H_

#include <optional>
#include <string>

#include "base/files/file_path.h"
#include "base/functional/callback_forward.h"
#include "base/values.h"

class Profile;

namespace luzarix::profile_extensions {

// An unpacked extension the service checked and laid into the profile.
struct Package {
  Package();
  ~Package();
  Package(const Package&);
  Package(Package&&);
  Package& operator=(Package&&);

  std::string id;
  // Public key the id is made from: base64, DER.
  std::string key;
  // Moved into the profile by the installation.
  base::FilePath folder;
  // Signed by the Chrome Web Store.
  bool from_store = false;
};

// `{id, key, folder, from_store?}`; nullopt for anything else.
std::optional<Package> ParsePackage(const base::DictValue* value);

// Runs with what went wrong; nullopt after an installation.
using InstallDone = base::OnceCallback<void(std::optional<std::string>)>;

// Installs |package| with Chrome's installer, switched on or off: an ordinary
// installed extension, updated when |profile| has it already. An extension
// that is to be off never runs. |done| does not run when |profile| closes
// meanwhile.
void InstallPackage(Profile& profile,
                    const Package& package,
                    bool enable,
                    InstallDone done);

}  // namespace luzarix::profile_extensions

#endif  // LUZARIX_BROWSER_PROFILE_EXTENSIONS_PACKAGE_INSTALL_H_
