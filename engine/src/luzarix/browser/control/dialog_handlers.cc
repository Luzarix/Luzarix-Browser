// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/control/dialog_handlers.h"

#include <optional>
#include <string>
#include <utility>

#include "base/functional/bind.h"
#include "base/memory/weak_ptr.h"
#include "base/strings/utf_string_conversions.h"
#include "base/task/single_thread_task_runner.h"
#include "chrome/browser/profiles/profile.h"
#include "content/public/browser/javascript_dialog_manager.h"
#include "content/public/browser/web_contents.h"
#include "content/public/browser/web_contents_delegate.h"
#include "luzarix/browser/control/insecure_sites.h"
#include "luzarix/browser/control/login_prompts.h"
#include "luzarix/browser/control/page_lookup.h"
#include "luzarix/browser/control/permission_prompts.h"
#include "luzarix/browser/hooks/dialog_events.h"
#include "luzarix/browser/input/window_focus.h"

namespace luzarix::control {

namespace {

void OnDialog(ContextRegistry* registry,
              const RpcEventCallback& emit,
              content::WebContents* contents,
              const hooks::PageDialog& dialog) {
  Profile* profile = Profile::FromBrowserContext(contents->GetBrowserContext())
                         ->GetOriginalProfile();
  const std::string id = registry->ProfileIdForPath(profile->GetPath());
  OpenContext* ctx = id.empty() ? nullptr : registry->Find(id);
  if (!ctx) {
    return;
  }
  base::DictValue params;
  params.Set("profile", id);
  params.Set("page", registry->EnsurePageId(*ctx, contents));
  params.Set("kind", std::string(dialog.kind));
  params.Set("message", base::UTF16ToUTF8(dialog.message));
  if (dialog.kind == "prompt") {
    params.Set("default_text", base::UTF16ToUTF8(dialog.default_text));
  }
  if (!dialog.origin.empty()) {
    params.Set("origin", dialog.origin);
  }
  emit.Run("dialog.opened", std::move(params));
}

// Runs behind the tasks that take the dialog's window away: the page has the
// focus again when the client goes on.
void ReplyWhenClosed(base::WeakPtr<content::WebContents> page,
                     RpcReplyCallback reply) {
  if (page) {
    input::ReturnPageFocus(page.get());
  }
  std::move(reply).Run(base::DictValue());
}

}  // namespace

void ReportDialogs(ContextRegistry& registry, RpcEventCallback emit) {
  hooks::SetDialogSink(
      base::BindRepeating(&OnDialog, base::Unretained(&registry), emit));
}

void StopReportingDialogs() {
  hooks::SetDialogSink(hooks::DialogSink());
}

bool IsDialogMethod(std::string_view method) {
  return method == "dialogs.answer";
}

void DispatchDialogMethod(ContextRegistry& registry,
                          std::string_view method,
                          const base::DictValue& params,
                          RpcReplyCallback reply,
                          RpcErrorCallback fail) {
  const std::string* profile_id = params.FindString("profile");
  OpenContext* ctx = profile_id ? registry.Find(*profile_id) : nullptr;
  content::WebContents* page =
      ctx ? ResolvePage(*ctx, params.FindString("page")) : nullptr;
  const std::optional<bool> accept = params.FindBool("accept");
  if (!page || !accept) {
    std::move(fail).Run(page ? "invalid_params" : "not_found",
                        page ? "accept is required" : "no such page");
    return;
  }
  content::JavaScriptDialogManager* manager =
      page->GetDelegate()
          ? page->GetDelegate()->GetJavaScriptDialogManager(page)
          : nullptr;
  const std::string* text = params.FindString("text");
  const std::u16string answer = text ? base::UTF8ToUTF16(*text) : u"";
  const bool answered = manager && manager->HandleJavaScriptDialog(
                                       page, *accept, text ? &answer : nullptr);
  // A script's dialog holds the page, so it goes first.
  if (!answered &&
      !AnswerLoginPrompt(*page, *accept, params.FindString("username"),
                         params.FindString("password")) &&
      !AnswerInsecureSite(*page, *accept) &&
      !AnswerPermissionPrompt(*page, *accept)) {
    std::move(fail).Run("not_found", "no dialog is open on the page");
    return;
  }
  base::SingleThreadTaskRunner::GetCurrentDefault()->PostTask(
      FROM_HERE,
      base::BindOnce(&ReplyWhenClosed, page->GetWeakPtr(), std::move(reply)));
}

}  // namespace luzarix::control
