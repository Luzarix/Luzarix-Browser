// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/control/chrome_defaults.h"

#include "base/values.h"
#include "chrome/common/pref_names.h"
#include "components/autofill/core/common/autofill_prefs.h"
#include "components/bookmarks/common/bookmark_pref_names.h"
#include "components/content_settings/core/browser/cookie_settings.h"
#include "components/content_settings/core/common/pref_names.h"
#include "components/omnibox/browser/omnibox_pref_names.h"
#include "components/payments/core/payment_prefs.h"
#include "components/prefs/pref_service.h"

namespace luzarix::control {

namespace {

// `prefetch::NetworkPredictionOptions::kStandard`: pages may be preloaded.
constexpr int kStandardPreloading = 0;

}  // namespace

void RestoreChromeDefaults(PrefService& preferences) {
  // Third-party cookies are blocked in incognito windows only.
  preferences.SetDefaultPrefValue(
      prefs::kCookieControlsMode,
      base::Value(static_cast<int>(
          content_settings::CookieControlsMode::kIncognitoOnly)));
  // `PaymentRequest.canMakePayment()` tells whether there is such an app; with
  // the setting off it answers "yes" to everything.
  preferences.SetDefaultPrefValue(payments::kCanMakePaymentEnabled,
                                  base::Value(true));
  // The `ping` attribute of links.
  preferences.SetDefaultPrefValue(prefs::kEnableHyperlinkAuditing,
                                  base::Value(true));
  // What was typed into a field before is suggested there: the open list takes
  // the arrows, Enter and Escape from the page.
  preferences.SetDefaultPrefValue(autofill::prefs::kAutofillProfileEnabled,
                                  base::Value(true));
  // Speculation rules, prerendering, early connections.
  preferences.SetDefaultPrefValue(prefs::kNetworkPredictionOptions,
                                  base::Value(kStandardPreloading));
  // The address bar leaves out "https://www." until somebody clicks into it.
  preferences.SetDefaultPrefValue(omnibox::kPreventUrlElisionsInOmnibox,
                                  base::Value(false));
  // The bar of bookmarks stands on the new tab page only: on every page it
  // would take its height from `innerHeight`.
  preferences.SetDefaultPrefValue(bookmarks::prefs::kShowBookmarkBar,
                                  base::Value(false));
}

void RefuseOtherProfiles(PrefService& local_state) {
  local_state.SetBoolean(prefs::kBrowserAddPersonEnabled, false);
  local_state.SetBoolean(prefs::kBrowserGuestModeEnabled, false);
}

}  // namespace luzarix::control
