// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_CONTROL_INSECURE_SITES_H_
#define LUZARIX_BROWSER_CONTROL_INSECURE_SITES_H_

namespace content {
class WebContents;
}

namespace luzarix::control {

// Whether Chrome asks over |page|, which is blank meanwhile, before it loads a
// site without HTTPS.
bool AsksAboutInsecureSite(content::WebContents& page);

// Presses "Continue to site", which the profile remembers for the site as
// Chrome does, or "Go back" in that dialog; false when |page| shows none.
bool AnswerInsecureSite(content::WebContents& page, bool accept);

}  // namespace luzarix::control

#endif  // LUZARIX_BROWSER_CONTROL_INSECURE_SITES_H_
