// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_PROFILE_EXTENSIONS_EXTENSION_WATCHER_H_
#define LUZARIX_BROWSER_PROFILE_EXTENSIONS_EXTENSION_WATCHER_H_

#include <string>
#include <vector>

#include "base/functional/callback.h"
#include "base/memory/raw_ref.h"
#include "base/memory/weak_ptr.h"
#include "base/scoped_observation.h"
#include "components/prefs/pref_change_registrar.h"
#include "extensions/browser/extension_registry.h"
#include "extensions/browser/extension_registry_observer.h"

class Profile;

namespace luzarix::profile_extensions {

// Tells the ids of the extensions that are on after every change to a profile's
// extensions: an installation, a removal, a switch, a pin; by the service or by
// the user in the window. Changes of one moment are told once. The closing of
// the profile and an update's own restart are no changes.
class ExtensionWatcher : public ::extensions::ExtensionRegistryObserver {
 public:
  using ChangedCallback =
      base::RepeatingCallback<void(std::vector<std::string> enabled)>;

  // |profile| outlives this object. |known| is what the service takes to be on:
  // told at once when it is not so.
  ExtensionWatcher(Profile& profile,
                   std::vector<std::string> known,
                   ChangedCallback changed);
  ~ExtensionWatcher() override;
  ExtensionWatcher(const ExtensionWatcher&) = delete;
  ExtensionWatcher& operator=(const ExtensionWatcher&) = delete;

  // ::extensions::ExtensionRegistryObserver:
  void OnExtensionLoaded(content::BrowserContext* browser_context,
                         const ::extensions::Extension* extension) override;
  void OnExtensionUnloaded(
      content::BrowserContext* browser_context,
      const ::extensions::Extension* extension,
      ::extensions::UnloadedExtensionReason reason) override;
  void OnExtensionInstalled(content::BrowserContext* browser_context,
                            const ::extensions::Extension* extension,
                            bool is_update) override;
  void OnExtensionUninstalled(content::BrowserContext* browser_context,
                              const ::extensions::Extension* extension,
                              ::extensions::UninstallReason reason) override;
  void OnShutdown(::extensions::ExtensionRegistry* registry) override;

 private:
  void Schedule();
  void Tell();

  const raw_ref<Profile> profile_;
  ChangedCallback changed_;
  bool scheduled_ = false;
  PrefChangeRegistrar prefs_;
  base::ScopedObservation<::extensions::ExtensionRegistry,
                          ::extensions::ExtensionRegistryObserver>
      registry_{this};
  base::WeakPtrFactory<ExtensionWatcher> weak_factory_{this};
};

}  // namespace luzarix::profile_extensions

#endif  // LUZARIX_BROWSER_PROFILE_EXTENSIONS_EXTENSION_WATCHER_H_
