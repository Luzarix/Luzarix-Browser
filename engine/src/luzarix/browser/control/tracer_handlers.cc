// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/control/tracer_handlers.h"

#include <optional>
#include <string>
#include <utility>

#include "base/functional/bind.h"
#include "base/numerics/safe_conversions.h"
#include "content/public/browser/web_contents.h"
#include "luzarix/browser/control/page_lookup.h"
#include "luzarix/browser/tracer/snapshot.h"

namespace luzarix::control {

namespace {

constexpr std::string_view kGroup = "tracer.";

struct Answer {
  RpcReplyCallback reply;
  RpcErrorCallback fail;
  uint64_t revision = 0;
};

void OnSnapshot(std::unique_ptr<Answer> answer,
                std::optional<tracer::Snapshot> snapshot) {
  if (!snapshot) {
    std::move(answer->fail)
        .Run("internal_error", "the page content could not be read");
    return;
  }
  std::move(answer->reply)
      .Run(base::DictValue()
               // An integer, as the model writes it: the service reads a u64.
               .Set("revision", base::saturated_cast<int>(answer->revision))
               .Set("model", std::move(snapshot->model)));
}

void Snapshot(OpenContext& ctx,
              content::WebContents* page,
              const std::string& page_id,
              const base::DictValue& params,
              RpcReplyCallback reply,
              RpcErrorCallback fail) {
  const std::string* format = params.FindString("format");
  const std::string* scope = params.FindString("scope");
  if ((format && *format != "json") ||
      params.FindBool("marks").value_or(false) || params.Find("root") ||
      (scope && *scope == "text")) {
    std::move(fail).Run("not_supported",
                        "this engine serves whole-page JSON snapshots only "
                        "(the text form, marks and roots come with WU-B5-05)");
    return;
  }
  tracer::SnapshotRequest request;
  request.scope = scope && *scope == "full" ? tracer::Scope::kFull
                                            : tracer::Scope::kInteractive;
  request.revision = ++ctx.tracer_revisions[page_id];
  auto answer = std::make_unique<Answer>();
  answer->reply = std::move(reply);
  answer->fail = std::move(fail);
  answer->revision = request.revision;
  tracer::TakeSnapshot(page, request,
                       base::BindOnce(&OnSnapshot, std::move(answer)));
}

}  // namespace

bool IsTracerMethod(std::string_view method) {
  return method.starts_with(kGroup);
}

void DispatchTracerMethod(ContextRegistry& registry,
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
  const std::string* page_id = params.FindString("page");
  content::WebContents* page = ResolvePage(*ctx, page_id);
  if (!page) {
    std::move(fail).Run("not_found", "no such page");
    return;
  }
  if (method != "tracer.snapshot") {
    std::move(fail).Run("not_supported",
                        std::string(method) + " comes with WU-B5-03");
    return;
  }
  Snapshot(*ctx, page, registry.EnsurePageId(*ctx, page), params,
           std::move(reply), std::move(fail));
}

}  // namespace luzarix::control
