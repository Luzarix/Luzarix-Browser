// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_CONTROL_LOGIN_PROMPTS_H_
#define LUZARIX_BROWSER_CONTROL_LOGIN_PROMPTS_H_

#include <string>

namespace content {
class WebContents;
}

namespace luzarix::control {

// Presses "Sign in" with |username| and |password| (null counts as empty), or
// "Cancel", in the login dialog |page| shows; false when it shows none.
bool AnswerLoginPrompt(content::WebContents& page,
                       bool accept,
                       const std::string* username,
                       const std::string* password);

}  // namespace luzarix::control

#endif  // LUZARIX_BROWSER_CONTROL_LOGIN_PROMPTS_H_
