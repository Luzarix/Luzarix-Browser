// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_CONTROL_SITE_SETTINGS_SHAPE_H_
#define LUZARIX_BROWSER_CONTROL_SITE_SETTINGS_SHAPE_H_

#include "base/values.h"

class PrefService;

namespace luzarix::control {

// The part of a profile's site settings (`profile.content_settings.exceptions`)
// a site can tell a browser by: permissions and remembered Client Hints, each
// as {type: {pattern: setting}}. Engagement scores, visit times and
// `last_modified` stamps change with every visit and stay out, so the digest of
// a moved profile equals the one taken before the move.
base::DictValue SiteSettingsShape(const base::DictValue& exceptions);

// The same shape read from a profile's prefs: each content setting type has its
// own registered pref (`profile.content_settings.exceptions.<type>`; the parent
// path is no pref, and reading an unregistered pref is fatal), types without a
// registered pref are left out.
base::DictValue SiteSettingsOf(const PrefService& prefs);

}  // namespace luzarix::control

#endif  // LUZARIX_BROWSER_CONTROL_SITE_SETTINGS_SHAPE_H_
