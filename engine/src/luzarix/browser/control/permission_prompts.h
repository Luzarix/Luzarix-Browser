// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_CONTROL_PERMISSION_PROMPTS_H_
#define LUZARIX_BROWSER_CONTROL_PERMISSION_PROMPTS_H_

#include "base/functional/callback.h"
#include "base/memory/raw_ptr.h"
#include "base/values.h"
#include "components/permissions/permission_request_manager.h"

namespace content {
class WebContents;
}

namespace luzarix::control {

// Tells of each prompt Chrome shows because a page asks for a permission, once
// however often its bubble is drawn again: {kind: "permission", message,
// origin, permissions}.
class PermissionPrompts
    : public permissions::PermissionRequestManager::Observer {
 public:
  using Sink = base::RepeatingCallback<void(base::DictValue prompt)>;

  PermissionPrompts(content::WebContents& page, Sink sink);
  PermissionPrompts(const PermissionPrompts&) = delete;
  PermissionPrompts& operator=(const PermissionPrompts&) = delete;
  ~PermissionPrompts() override;

 private:
  // permissions::PermissionRequestManager::Observer:
  void OnPromptAdded() override;
  void OnRequestsFinalized() override;
  void OnPermissionRequestManagerDestructed() override;

  raw_ptr<permissions::PermissionRequestManager> manager_;
  const Sink sink_;
  bool told_ = false;
};

// Presses "Allow" or "Block" of the prompt |page| shows; false when it shows
// none.
bool AnswerPermissionPrompt(content::WebContents& page, bool accept);

}  // namespace luzarix::control

#endif  // LUZARIX_BROWSER_CONTROL_PERMISSION_PROMPTS_H_
