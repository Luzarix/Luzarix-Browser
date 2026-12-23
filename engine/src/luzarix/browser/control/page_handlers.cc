// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/control/page_handlers.h"

#include <string>
#include <utility>

#include "base/containers/fixed_flat_map.h"
#include "base/time/time.h"
#include "content/public/browser/web_contents.h"
#include "luzarix/browser/control/isolated_eval.h"
#include "luzarix/browser/control/page_call.h"
#include "luzarix/browser/control/page_image.h"
#include "luzarix/browser/control/page_lookup.h"
#include "luzarix/browser/control/page_navigation.h"
#include "luzarix/browser/control/page_pdf.h"
#include "luzarix/browser/control/page_window.h"

namespace luzarix::control {

namespace {

void EvaluateScript(PageCall call) {
  const std::string* expression = call.params->FindString("expression");
  if (!expression) {
    std::move(call.fail).Run("invalid_params", "missing expression");
    return;
  }
  const std::string* world = call.params->FindString("world");
  EvaluateInPage(
      call.page, *expression, !world || *world != "main",
      call.params->FindBool("await_promise").value_or(true),
      base::Milliseconds(call.params->FindInt("timeout_ms").value_or(30000)),
      std::move(call.reply));
}

struct Method {
  void (*handler)(PageCall);
  // The call works on a page that is open already.
  bool on_page = true;
};

constexpr auto kMethods = base::MakeFixedFlatMap<std::string_view, Method>({
    {"pages.list", {&ListPages, false}},
    {"pages.open", {&OpenPage, false}},
    {"pages.close", {&ClosePage}},
    {"pages.activate", {&ActivatePage}},
    {"pages.navigate", {&NavigatePage}},
    {"pages.reload", {&ReloadPage}},
    {"pages.back", {&GoBack}},
    {"pages.forward", {&GoForward}},
    {"pages.resize", {&ResizePage}},
    {"pages.screenshot", {&TakeScreenshot}},
    {"pages.marked", {&TakeScreenshot}},
    {"pages.pdf", {&PrintPage}},
    {"script.evaluate", {&EvaluateScript}},
});

}  // namespace

bool IsPageMethod(std::string_view method) {
  return kMethods.contains(method);
}

void DispatchPageMethod(ContextRegistry& registry,
                        std::string_view method,
                        const base::DictValue& params,
                        RpcReplyCallback reply,
                        RpcErrorCallback fail) {
  const std::string* profile_id = params.FindString("profile");
  OpenContext* ctx = profile_id ? registry.Find(*profile_id) : nullptr;
  if (!ctx) {
    std::move(fail).Run("not_found", "unknown context");
    return;
  }
  const Method& known = kMethods.at(method);
  content::WebContents* page =
      known.on_page ? ResolvePage(*ctx, params.FindString("page")) : nullptr;
  if (known.on_page && !page) {
    std::move(fail).Run("not_found", "page not found");
    return;
  }
  known.handler({raw_ref(registry), raw_ref(*ctx), page, raw_ref(params),
                 std::move(reply), std::move(fail)});
}

}  // namespace luzarix::control
