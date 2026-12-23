// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/control/login_prompts.h"

#include <algorithm>
#include <vector>

#include "base/strings/utf_string_conversions.h"
#include "chrome/browser/ui/login/login_handler.h"
#include "content/public/browser/web_contents.h"

namespace luzarix::control {

bool AnswerLoginPrompt(content::WebContents& page,
                       bool accept,
                       const std::string* username,
                       const std::string* password) {
  const std::vector<LoginHandler*> open =
      LoginHandler::GetAllLoginHandlersForTest();
  const auto found =
      std::ranges::find(open, &page, &LoginHandler::web_contents);
  if (found == open.end()) {
    return false;
  }
  if (accept) {
    (*found)->SetAuth(base::UTF8ToUTF16(username ? *username : std::string()),
                      base::UTF8ToUTF16(password ? *password : std::string()));
  } else {
    (*found)->CancelAuth(/*notify_others=*/true);
  }
  return true;
}

}  // namespace luzarix::control
