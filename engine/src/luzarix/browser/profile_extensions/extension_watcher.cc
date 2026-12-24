// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/profile_extensions/extension_watcher.h"

#include <algorithm>
#include <utility>

#include "base/functional/bind.h"
#include "base/location.h"
#include "base/task/sequenced_task_runner.h"
#include "chrome/browser/profiles/profile.h"
#include "extensions/browser/pref_names.h"
#include "extensions/browser/unloaded_extension_reason.h"
#include "luzarix/browser/profile_extensions/installed_extensions.h"

namespace luzarix::profile_extensions {

using ::extensions::Extension;
using ::extensions::UnloadedExtensionReason;

ExtensionWatcher::ExtensionWatcher(Profile& profile,
                                   std::vector<std::string> known,
                                   ChangedCallback changed)
    : profile_(profile), changed_(std::move(changed)) {
  registry_.Observe(::extensions::ExtensionRegistry::Get(&profile));
  prefs_.Init(profile.GetPrefs());
  prefs_.Add(
      ::extensions::pref_names::kPinnedExtensions,
      base::BindRepeating(&ExtensionWatcher::Schedule, base::Unretained(this)));
  std::ranges::sort(known);
  if (known != EnabledExtensions(profile)) {
    Schedule();
  }
}

ExtensionWatcher::~ExtensionWatcher() = default;

void ExtensionWatcher::OnExtensionLoaded(content::BrowserContext*,
                                         const Extension*) {
  Schedule();
}

void ExtensionWatcher::OnExtensionUnloaded(content::BrowserContext*,
                                           const Extension*,
                                           UnloadedExtensionReason reason) {
  if (reason != UnloadedExtensionReason::PROFILE_SHUTDOWN &&
      reason != UnloadedExtensionReason::UPDATE) {
    Schedule();
  }
}

void ExtensionWatcher::OnExtensionInstalled(content::BrowserContext*,
                                            const Extension*,
                                            bool) {
  Schedule();
}

void ExtensionWatcher::OnExtensionUninstalled(content::BrowserContext*,
                                              const Extension*,
                                              ::extensions::UninstallReason) {
  Schedule();
}

void ExtensionWatcher::OnShutdown(::extensions::ExtensionRegistry*) {
  // The profile closes: whatever waits is not told any more.
  weak_factory_.InvalidateWeakPtrs();
  prefs_.Reset();
  registry_.Reset();
}

void ExtensionWatcher::Schedule() {
  if (scheduled_) {
    return;
  }
  scheduled_ = true;
  base::SequencedTaskRunner::GetCurrentDefault()->PostTask(
      FROM_HERE,
      base::BindOnce(&ExtensionWatcher::Tell, weak_factory_.GetWeakPtr()));
}

void ExtensionWatcher::Tell() {
  scheduled_ = false;
  changed_.Run(EnabledExtensions(*profile_));
}

}  // namespace luzarix::profile_extensions
