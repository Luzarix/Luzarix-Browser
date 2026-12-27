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
#include "luzarix/browser/control/tracer_watch.h"
#include "luzarix/browser/tracer/snapshot.h"
#include "ui/gfx/geometry/point_f.h"

namespace luzarix::control {

namespace {

constexpr std::string_view kGroup = "tracer.";

// The nodes `tracer.query` answers with unless asked for another number.
constexpr int kDefaultQueryLimit = 100;

// What of a snapshot a method answers with: the model with its revision, its
// nodes (`tracer.query`), its only node (`tracer.at_point`).
enum class Wanted { kModel, kNodes, kNode };

struct Answer {
  RpcReplyCallback reply;
  RpcErrorCallback fail;
  uint64_t revision = 0;
  Wanted wanted = Wanted::kModel;
};

void OnSnapshot(
    std::unique_ptr<Answer> answer,
    base::expected<tracer::Snapshot, tracer::SnapshotProblem> snapshot) {
  if (!snapshot.has_value()) {
    ReportProblem(snapshot.error(), std::move(answer->fail));
    return;
  }
  base::DictValue out;
  base::ListValue& nodes = *snapshot->model.FindList("nodes");
  if (answer->wanted == Wanted::kNodes) {
    out.Set("nodes", std::move(nodes));
  } else if (answer->wanted == Wanted::kNode) {
    if (!nodes.empty()) {
      out.Set("node", std::move(nodes[0]));
    }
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
          Wanted wanted,
          RpcReplyCallback reply,
          RpcErrorCallback fail) {
  auto answer = std::make_unique<Answer>();
  answer->reply = std::move(reply);
  answer->fail = std::move(fail);
  answer->revision = request.revision;
  answer->wanted = wanted;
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
      params.FindBool("marks").value_or(false)) {
    std::move(fail).Run("not_supported",
                        "this engine serves JSON snapshots without marks");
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
  if (const std::string* root = params.FindString("root")) {
    request.root = tracer::ParseNodeRef(*root);
    if (!request.root || request.scope == tracer::Scope::kText) {
      std::move(fail).Run(request.root ? "not_supported" : "invalid_params",
                          request.root ? "readable text is of the whole page"
                                       : "a root is a node reference");
      return;
    }
  }
  request.revision = ++target.ctx->tracer_revisions[target.page_id];
  Take(target, request, Wanted::kModel, std::move(reply), std::move(fail));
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
  Take(target, request, Wanted::kNodes, std::move(reply), std::move(fail));
}

void AtPoint(const Target& target,
             const base::DictValue& params,
             RpcReplyCallback reply,
             RpcErrorCallback fail) {
  tracer::SnapshotRequest request;
  request.scope = tracer::Scope::kFull;
  request.point =
      gfx::PointF(static_cast<float>(params.FindDouble("x").value_or(-1)),
                  static_cast<float>(params.FindDouble("y").value_or(-1)));
  Take(target, request, Wanted::kNode, std::move(reply), std::move(fail));
}

}  // namespace

void ReportProblem(tracer::SnapshotProblem problem, RpcErrorCallback fail) {
  switch (problem) {
    case tracer::SnapshotProblem::kInvalidQuery:
      std::move(fail).Run("invalid_params",
                          "the selector or expression does not parse");
      return;
    case tracer::SnapshotProblem::kNoSuchNode:
      std::move(fail).Run("not_found", "no such node");
      return;
    case tracer::SnapshotProblem::kNoAnswer:
      std::move(fail).Run("timeout", "the page does not answer");
      return;
    case tracer::SnapshotProblem::kNoContent:
      std::move(fail).Run("internal_error",
                          "the page content could not be read");
      return;
  }
}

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
  if (method == "tracer.unwatch") {
    const std::string* watch = params.FindString("watch");
    if (watch && CloseWatch(*ctx, *watch)) {
      std::move(reply).Run(base::DictValue());
    } else {
      std::move(fail).Run("not_found", "no such watch");
    }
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
  } else if (method == "tracer.at_point") {
    AtPoint(target, params, std::move(reply), std::move(fail));
  } else if (method == "tracer.watch") {
    std::move(reply).Run(base::DictValue().Set(
        "watch", OpenWatch(registry, *ctx, page, target.page_id,
                           params.FindInt("min_interval_ms"))));
  } else {
    std::move(fail).Run("not_supported",
                        "this engine has no " + std::string(method));
  }
}

}  // namespace luzarix::control
