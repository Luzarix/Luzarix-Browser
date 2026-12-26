// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/profile_extensions/extension_changes.h"

#include <algorithm>
#include <optional>
#include <utility>

#include "base/barrier_callback.h"
#include "base/functional/bind.h"
#include "base/functional/callback.h"
#include "base/functional/callback_helpers.h"
#include "base/location.h"
#include "base/memory/weak_ptr.h"
#include "base/one_shot_event.h"
#include "chrome/browser/profiles/profile.h"
#include "extensions/browser/extension_system.h"
#include "luzarix/browser/profile_extensions/installed_extensions.h"

namespace luzarix::profile_extensions {

namespace {

using PreparedCallback = base::OnceCallback<void(std::vector<std::string>)>;

std::vector<std::string> Texts(const base::ListValue* list) {
  std::vector<std::string> texts;
  if (list) {
    for (const base::Value& item : *list) {
      if (item.is_string()) {
        texts.push_back(item.GetString());
      }
    }
  }
  return texts;
}

void Finish(base::WeakPtr<Profile> profile,
            std::vector<std::string> pin,
            std::vector<std::string> unpin,
            PreparedCallback done,
            std::vector<std::optional<std::string>> problems) {
  if (!profile) {
    return;
  }
  for (const std::string& id : unpin) {
    PinExtension(*profile, id, false);
  }
  for (const std::string& id : pin) {
    PinExtension(*profile, id, true);
  }
  std::vector<std::string> failed;
  for (std::optional<std::string>& problem : problems) {
    if (problem) {
      failed.push_back(std::move(*problem));
    }
  }
  std::move(done).Run(std::move(failed));
}

void Change(base::WeakPtr<Profile> profile,
            ExtensionSettings settings,
            PreparedCallback done) {
  if (!profile) {
    return;
  }
  for (const std::string& id : settings.remove) {
    RemoveExtension(*profile, id, base::DoNothing());
  }
  auto barrier = base::BarrierCallback<std::optional<std::string>>(
      settings.install.size(),
      base::BindOnce(&Finish, profile, std::move(settings.pin),
                     std::move(settings.unpin), std::move(done)));
  for (const Package& package : settings.install) {
    InstallPackage(*profile, package,
                   std::ranges::contains(settings.enabled, package.id),
                   barrier);
  }
}

}  // namespace

ExtensionSettings::ExtensionSettings() = default;
ExtensionSettings::~ExtensionSettings() = default;
ExtensionSettings::ExtensionSettings(ExtensionSettings&&) = default;
ExtensionSettings& ExtensionSettings::operator=(ExtensionSettings&&) = default;

bool ExtensionSettings::HasChanges() const {
  return !remove.empty() || !install.empty() || !pin.empty() || !unpin.empty();
}

ExtensionSettings ParseExtensionSettings(const base::DictValue& settings) {
  ExtensionSettings parsed;
  parsed.enabled = Texts(settings.FindList("extensions"));
  const base::DictValue* changes = settings.FindDict("extension_changes");
  if (!changes) {
    return parsed;
  }
  parsed.remove = Texts(changes->FindList("remove"));
  parsed.pin = Texts(changes->FindList("pin"));
  parsed.unpin = Texts(changes->FindList("unpin"));
  if (const base::ListValue* install = changes->FindList("install")) {
    for (const base::Value& item : *install) {
      if (std::optional<Package> package = ParsePackage(item.GetIfDict())) {
        parsed.install.push_back(std::move(*package));
      }
    }
  }
  return parsed;
}

void PrepareExtensions(Profile& profile,
                       ExtensionSettings settings,
                       PreparedCallback done) {
  // An extension that goes and comes again (the package replaces files nobody
  // confirmed) is off until its own files are there.
  std::vector<std::string> on = settings.enabled;
  std::erase_if(on, [&settings](const std::string& id) {
    return std::ranges::contains(settings.remove, id);
  });
  SwitchToExactly(profile, on);
  if (!settings.HasChanges()) {
    std::move(done).Run({});
    return;
  }
  ::extensions::ExtensionSystem::Get(&profile)->ready().Post(
      FROM_HERE, base::BindOnce(&Change, profile.GetWeakPtr(),
                                std::move(settings), std::move(done)));
}

}  // namespace luzarix::profile_extensions
