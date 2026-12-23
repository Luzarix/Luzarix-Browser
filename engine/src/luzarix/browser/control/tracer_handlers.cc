// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/control/tracer_handlers.h"

#include <algorithm>
#include <memory>
#include <optional>
#include <string>
#include <utility>

#include "base/functional/bind.h"
#include "base/memory/raw_ptr.h"
#include "base/memory/raw_ref.h"
#include "base/numerics/safe_conversions.h"
#include "content/public/browser/web_contents.h"
#include "luzarix/browser/control/page_lookup.h"
#include "luzarix/browser/tracer/snapshot.h"

namespace luzarix::control {

namespace {

constexpr std::string_view kGroup = "tracer.";

// The nodes `tracer.query` answers with unless asked for another number.
constexpr int kDefaultQueryLimit = 100;

struct Answer {
  RpcReplyCallback reply;
  RpcErrorCallback fail;
  uint64_t revision = 0;
  // `tracer.query`: only the nodes.
  bool nodes_only = false;
};

void OnSnapshot(
    std::unique_ptr<Answer> answer,
    base::expected<tracer::Snapshot, tracer::SnapshotProblem> snapshot) {
  if (!snapshot.has_value()) {
    if (snapshot.error() == tracer::SnapshotProblem::kInvalidQuery) {
      std::move(answer->fail)
          .Run("invalid_params", "the selector or expression does not parse");
    } else {
      std::move(answer->fail)
          .Run("internal_error", "the page content could not be read");
    }
    return;
  }
  base::DictValue out;
  if (answer->nodes_only) {
    out.Set("nodes", std::move(*snapshot->model.FindList("nodes")));
  } else {
    // An integer, as the model writes it: the service reads a u64.
    out.Set("revision", base::saturated_cast<int>(answer->revision));
    out.Set("model", std::move(snapshot->model));
  }
  std::move(answer->reply).Run(std::move(out));
}

// What a page-level tracer call works on.
struct Target {
  raw_ref<OpenContext> ctx;
  raw_ptr<content::WebContents> page;
  std::string page_id;
};

void Take(const Target& target,
          const tracer::SnapshotRequest& request,
          bool nodes_only,
          RpcReplyCallback reply,
          RpcErrorCallback fail) {
  auto answer = std::make_unique<Answer>();
  answer->reply = std::move(reply);
  answer->fail = std::move(fail);
  answer->revision = request.revision;
  answer->nodes_only = nodes_only;
  tracer::TakeSnapshot(target.page, request,
                       base::BindOnce(&OnSnapshot, std::move(answer)));
}

void Snapshot(const Target& target,
              const base::DictValue& params,
              RpcReplyCallback reply,
              RpcErrorCallback fail) {
  // The text form is made from the model by the service.
  const std::string* format = params.FindString("format");
  if ((format && *format != "json") ||
      params.FindBool("marks").value_or(false) || params.Find("root")) {
    std::move(fail).Run("not_supported",
                        "this engine serves whole-page JSON snapshots only "
                        "(marks and roots come with WU-B5-05)");
    return;
  }
  const std::string* scope = params.FindString("scope");
  tracer::SnapshotRequest request;
  if (scope && *scope != "interactive") {
    request.scope =
        *scope == "text" ? tracer::Scope::kText : tracer::Scope::kFull;
  }
  if (const std::optional<int> most = params.FindInt("max_nodes")) {
    request.max_nodes = static_cast<size_t>(std::max(*most, 1));
  }
  request.revision = ++target.ctx->tracer_revisions[target.page_id];
  Take(target, request, /*nodes_only=*/false, std::move(reply),
       std::move(fail));
}

void Query(const Target& target,
           const base::DictValue& params,
           RpcReplyCallback reply,
           RpcErrorCallback fail) {
  const base::DictValue* query = params.FindDict("query");
  tracer::SnapshotRequest request;
  request.scope = tracer::Scope::kFull;
  request.query = query ? tracer::ParseNodeQuery(*query) : std::nullopt;
  if (!request.query) {
    std::move(fail).Run("invalid_params",
                        "a query is one of css, xpath, text, role");
    return;
  }
  request.max_nodes = static_cast<size_t>(
      std::max(params.FindInt("limit").value_or(kDefaultQueryLimit), 1));
  Take(target, request, /*nodes_only=*/true, std::move(reply), std::move(fail));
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
  const Target target{raw_ref(*ctx), page, registry.EnsurePageId(*ctx, page)};
  if (method == "tracer.snapshot") {
    Snapshot(target, params, std::move(reply), std::move(fail));
  } else if (method == "tracer.query") {
    Query(target, params, std::move(reply), std::move(fail));
  } else {
    std::move(fail).Run("not_supported",
                        std::string(method) + " comes with WU-B5-03");
  }
}

}  // namespace luzarix::control
