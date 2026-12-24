// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/profile_extensions/installed_extensions.h"

#include <algorithm>
#include <utility>

#include "base/functional/callback.h"
#include "base/memory/scoped_refptr.h"
#include "chrome/browser/extensions/extension_action_dispatcher.h"
#include "chrome/browser/profiles/profile.h"
#include "extensions/browser/disable_reason.h"
#include "extensions/browser/extension_prefs.h"
#include "extensions/browser/extension_registrar.h"
#include "extensions/browser/extension_registry.h"
#include "extensions/browser/ui_util.h"
#include "extensions/browser/uninstall_reason.h"
#include "extensions/common/extension.h"
#include "extensions/common/extension_id.h"
#include "extensions/common/extension_set.h"

namespace luzarix::profile_extensions {

namespace {

using ::extensions::Extension;
using ::extensions::ExtensionPrefs;
using ::extensions::ExtensionRegistrar;
using ::extensions::ExtensionRegistry;
using ::extensions::disable_reason::DISABLE_USER_ACTION;

// The extensions chrome://extensions shows: not the browser's own.
std::vector<scoped_refptr<const Extension>> UserExtensions(Profile& profile) {
  std::vector<scoped_refptr<const Extension>> found;
  const ::extensions::ExtensionSet all =
      ExtensionRegistry::Get(&profile)->GenerateInstalledExtensionsSet();
  for (const scoped_refptr<const Extension>& extension : all) {
    if (::extensions::ui_util::ShouldDisplayInExtensionSettings(*extension)) {
      found.push_back(extension);
    }
  }
  return found;
}

// The extension |id| of the user, or null.
scoped_refptr<const Extension> UserExtension(Profile& profile,
                                             const std::string& id) {
  const Extension* extension =
      ExtensionRegistry::Get(&profile)->GetInstalledExtension(id);
  if (!extension ||
      !::extensions::ui_util::ShouldDisplayInExtensionSettings(*extension)) {
    return nullptr;
  }
  return extension;
}

bool IsOn(Profile& profile, const std::string& id) {
  return ExtensionRegistrar::Get(&profile)->IsExtensionEnabled(id);
}

base::DictValue Describe(Profile& profile, const Extension& extension) {
  const ::extensions::ExtensionIdList pinned =
      ExtensionPrefs::Get(&profile)->GetPinnedExtensions();
  return base::DictValue()
      .Set("id", extension.id())
      .Set("name", extension.name())
      .Set("version", extension.VersionString())
      .Set("enabled", IsOn(profile, extension.id()))
      .Set("pinned", std::ranges::contains(pinned, extension.id()))
      .Set("folder", extension.path().AsUTF8Unsafe());
}

}  // namespace

base::ListValue ListExtensions(Profile& profile) {
  base::ListValue list;
  for (const auto& extension : UserExtensions(profile)) {
    list.Append(Describe(profile, *extension));
  }
  return list;
}

std::optional<base::DictValue> DescribeExtension(Profile& profile,
                                                 const std::string& id) {
  const scoped_refptr<const Extension> extension = UserExtension(profile, id);
  if (!extension) {
    return std::nullopt;
  }
  return Describe(profile, *extension);
}

std::vector<std::string> EnabledExtensions(Profile& profile) {
  std::vector<std::string> on;
  for (const auto& extension : UserExtensions(profile)) {
    if (IsOn(profile, extension->id())) {
      on.push_back(extension->id());
    }
  }
  std::ranges::sort(on);
  return on;
}

void SwitchExtension(Profile& profile, const std::string& id, bool on) {
  const scoped_refptr<const Extension> extension = UserExtension(profile, id);
  if (!extension || IsOn(profile, id) == on) {
    return;
  }
  ExtensionRegistrar* registrar = ExtensionRegistrar::Get(&profile);
  if (on) {
    registrar->GrantPermissionsAndEnableExtension(*extension);
  } else {
    registrar->DisableExtension(id, {DISABLE_USER_ACTION});
  }
}

void SwitchToExactly(Profile& profile, const std::vector<std::string>& on) {
  ExtensionRegistrar* registrar = ExtensionRegistrar::Get(&profile);
  const ExtensionPrefs* prefs = ExtensionPrefs::Get(&profile);
  for (const auto& extension : UserExtensions(profile)) {
    const std::string id = extension->id();
    const bool is_on = IsOn(profile, id);
    if (!std::ranges::contains(on, id)) {
      if (is_on) {
        registrar->DisableExtension(id, {DISABLE_USER_ACTION});
      }
    } else if (!is_on && prefs->HasOnlyDisableReason(id, DISABLE_USER_ACTION)) {
      registrar->EnableExtension(id);
    }
  }
}

void PinExtension(Profile& profile, const std::string& id, bool pinned) {
  if (!UserExtension(profile, id)) {
    return;
  }
  ExtensionPrefs* prefs = ExtensionPrefs::Get(&profile);
  ::extensions::ExtensionIdList list = prefs->GetPinnedExtensions();
  if (std::ranges::contains(list, id) == pinned) {
    return;
  }
  if (pinned) {
    list.push_back(id);
  } else {
    std::erase(list, id);
  }
  // The toolbar follows the preference; the extension hears of it as after a
  // click on the pin (ToolbarActionsModel::SetActionVisibility).
  prefs->SetPinnedExtensions(list);
  ::extensions::ExtensionActionDispatcher::Get(&profile)
      ->OnActionPinnedStateChanged(id, pinned);
}

bool RemoveExtension(Profile& profile,
                     const std::string& id,
                     base::OnceClosure done) {
  if (!UserExtension(profile, id)) {
    return false;
  }
  return ExtensionRegistrar::Get(&profile)->UninstallExtension(
      id, ::extensions::UNINSTALL_REASON_INTERNAL_MANAGEMENT, nullptr,
      std::move(done));
}

}  // namespace luzarix::profile_extensions
