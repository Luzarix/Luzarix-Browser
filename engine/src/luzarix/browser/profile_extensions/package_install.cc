// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/profile_extensions/package_install.h"

#include <utility>

#include "base/functional/bind.h"
#include "base/functional/callback.h"
#include "base/location.h"
#include "base/memory/scoped_refptr.h"
#include "base/memory/weak_ptr.h"
#include "base/one_shot_event.h"
#include "base/strings/utf_string_conversions.h"
#include "chrome/browser/profiles/profile.h"
#include "components/crx_file/id_util.h"
#include "extensions/browser/crx_installer.h"
#include "extensions/browser/disable_reason.h"
#include "extensions/browser/extension_prefs.h"
#include "extensions/browser/extension_registry.h"
#include "extensions/browser/extension_system.h"
#include "extensions/browser/install/crx_install_error.h"
#include "luzarix/browser/profile_extensions/installed_extensions.h"

namespace luzarix::profile_extensions {

namespace {

using ::extensions::CrxInstaller;
using ::extensions::CrxInstallError;
using ::extensions::ExtensionPrefs;
using ::extensions::ExtensionRegistry;
using ::extensions::disable_reason::DISABLE_USER_ACTION;

bool IsInstalled(Profile& profile, const std::string& id) {
  return ExtensionRegistry::Get(&profile)->GetInstalledExtension(id) != nullptr;
}

void OnInstalled(base::WeakPtr<Profile> profile,
                 std::string id,
                 bool enable,
                 InstallDone done,
                 const std::optional<CrxInstallError>& error) {
  if (!profile) {
    return;
  }
  if (error) {
    if (!IsInstalled(*profile, id)) {
      // What Start() noted for an extension that did not come.
      ExtensionPrefs::Get(profile.get())->DeleteExtensionPrefs(id);
    }
    std::move(done).Run(base::UTF16ToUTF8(error->message()));
    return;
  }
  SwitchExtension(*profile, id, enable);
  std::move(done).Run(std::nullopt);
}

void Start(base::WeakPtr<Profile> profile,
           Package package,
           bool enable,
           InstallDone done) {
  if (!profile) {
    return;
  }
  if (!enable) {
    // An installation keeps the disable reasons the preferences have for the
    // id (ExtensionRegistrar::GetDisableReasonsOnInstalled).
    SwitchExtension(*profile, package.id, false);
    ExtensionPrefs::Get(profile.get())
        ->AddDisableReason(package.id, DISABLE_USER_ACTION);
  }
  scoped_refptr<CrxInstaller> installer =
      CrxInstaller::CreateSilent(profile.get());
  installer->set_expected_id(package.id);
  installer->set_allow_silent_install(true);
  installer->set_is_gallery_install(package.from_store);
  installer->set_install_immediately(true);
  installer->AddInstallerCallback(base::BindOnce(
      &OnInstalled, profile, package.id, enable, std::move(done)));
  installer->InstallUnpackedCrx(package.id, package.key, package.folder);
}

}  // namespace

Package::Package() = default;
Package::~Package() = default;
Package::Package(const Package&) = default;
Package::Package(Package&&) = default;
Package& Package::operator=(Package&&) = default;

std::optional<Package> ParsePackage(const base::DictValue* value) {
  const std::string* id = value ? value->FindString("id") : nullptr;
  const std::string* key = value ? value->FindString("key") : nullptr;
  const std::string* folder = value ? value->FindString("folder") : nullptr;
  if (!id || !key || !folder || key->empty() || folder->empty() ||
      !crx_file::id_util::IdIsValid(*id)) {
    return std::nullopt;
  }
  Package package;
  package.id = *id;
  package.key = *key;
  package.folder = base::FilePath::FromUTF8Unsafe(*folder);
  package.from_store = value->FindBool("from_store").value_or(false);
  return package;
}

void InstallPackage(Profile& profile,
                    const Package& package,
                    bool enable,
                    InstallDone done) {
  ::extensions::ExtensionSystem::Get(&profile)->ready().Post(
      FROM_HERE, base::BindOnce(&Start, profile.GetWeakPtr(), package, enable,
                                std::move(done)));
}

}  // namespace luzarix::profile_extensions
