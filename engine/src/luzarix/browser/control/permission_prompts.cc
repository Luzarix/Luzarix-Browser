// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/control/permission_prompts.h"

#include <string>
#include <utility>
#include <variant>

#include "base/strings/utf_string_conversions.h"
#include "components/permissions/permission_request.h"
#include "components/permissions/request_type.h"
#include "content/public/browser/web_contents.h"
#include "url/gurl.h"
#include "url/origin.h"

namespace luzarix::control {

namespace {

using permissions::PermissionRequestManager;

// The name lba/1 gives the permission in `permissions.set`, or Chrome's own.
std::string NameOf(permissions::RequestType type) {
  switch (type) {
    case permissions::RequestType::kCameraStream:
      return "camera";
    case permissions::RequestType::kMicStream:
      return "microphone";
    case permissions::RequestType::kClipboard:
      return "clipboard_read";
    case permissions::RequestType::kMidiSysex:
      return "midi";
    default:
      return permissions::PermissionKeyForRequestType(type);
  }
}

}  // namespace

PermissionPrompts::PermissionPrompts(content::WebContents& page, Sink sink)
    : manager_(PermissionRequestManager::FromWebContents(&page)),
      sink_(std::move(sink)) {
  if (manager_) {
    manager_->AddObserver(this);
  }
}

PermissionPrompts::~PermissionPrompts() {
  if (manager_) {
    manager_->RemoveObserver(this);
  }
}

void PermissionPrompts::OnPromptAdded() {
  if (told_) {
    return;
  }
  told_ = true;
  std::string message;
  base::ListValue names;
  for (const auto& request : manager_->Requests()) {
    message += (message.empty() ? "" : "\n") +
               base::UTF16ToUTF8(request->GetMessageTextFragment());
    names.Append(NameOf(request->request_type()));
  }
  sink_.Run(
      base::DictValue()
          .Set("kind", "permission")
          .Set("message", std::move(message))
          .Set("origin",
               url::Origin::Create(manager_->GetRequestingOrigin()).Serialize())
          .Set("permissions", std::move(names)));
}

void PermissionPrompts::OnRequestsFinalized() {
  told_ = false;
}

void PermissionPrompts::OnPermissionRequestManagerDestructed() {
  manager_ = nullptr;
}

bool AnswerPermissionPrompt(content::WebContents& page, bool accept) {
  PermissionRequestManager* manager =
      PermissionRequestManager::FromWebContents(&page);
  if (!manager || !manager->IsRequestInProgress()) {
    return false;
  }
  if (accept) {
    manager->Accept(std::monostate());
  } else {
    manager->Deny(std::monostate());
  }
  return true;
}

}  // namespace luzarix::control
