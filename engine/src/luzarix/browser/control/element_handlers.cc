// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/control/element_handlers.h"

#include <optional>
#include <string>
#include <utility>
#include <vector>

#include "base/files/file_path.h"
#include "base/functional/bind.h"
#include "base/time/time.h"
#include "content/public/browser/web_contents.h"
#include "luzarix/browser/control/file_chooser.h"
#include "luzarix/browser/control/page_lookup.h"
#include "luzarix/browser/control/tracer_handlers.h"
#include "luzarix/browser/tracer/snapshot.h"
#include "ui/gfx/geometry/rect_f.h"

namespace luzarix::control {

namespace {

base::DictValue RectValue(const gfx::RectF& rect) {
  base::DictValue out;
  out.Set("x", rect.x());
  out.Set("y", rect.y());
  out.Set("width", rect.width());
  out.Set("height", rect.height());
  return out;
}

void OnLocated(
    RpcReplyCallback reply,
    RpcErrorCallback fail,
    base::expected<tracer::Snapshot, tracer::SnapshotProblem> snapshot) {
  if (!snapshot.has_value()) {
    ReportProblem(snapshot.error(), std::move(fail));
    return;
  }
  base::ListValue& nodes = *snapshot->model.FindList("nodes");
  if (nodes.empty()) {
    std::move(fail).Run("not_found", "no such element");
    return;
  }
  tracer::NodeAction& action = snapshot->action;
  base::DictValue out;
  out.Set("node", std::move(nodes[0]));
  out.Set("viewport", std::move(*snapshot->model.FindDict("viewport")));
  if (action.press) {
    base::DictValue press;
    press.Set("x", action.press->point.x());
    press.Set("y", action.press->point.y());
    press.Set("area", RectValue(action.press->area));
    out.Set("press", std::move(press));
  }
  if (action.scroller) {
    out.Set("scroller", RectValue(*action.scroller));
  }
  if (!action.options.empty()) {
    out.Set("options", std::move(action.options));
  }
  std::move(reply).Run(std::move(out));
}

void Locate(content::WebContents* page,
            const base::DictValue& params,
            RpcReplyCallback reply,
            RpcErrorCallback fail) {
  tracer::SnapshotRequest request;
  request.scope = tracer::Scope::kFull;
  request.with_selectors = false;
  request.max_nodes = 1;
  request.whole_root = false;
  const base::DictValue* element = params.FindDict("element");
  if (const std::string* ref = element ? element->FindString("ref") : nullptr) {
    request.root = tracer::ParseNodeRef(*ref);
  } else if (const base::DictValue* query =
                 element ? element->FindDict("query") : nullptr) {
    request.query = tracer::ParseNodeQuery(*query);
  }
  if (!request.root && !request.query) {
    std::move(fail).Run("invalid_params",
                        "an element is a node reference or a query");
    return;
  }
  tracer::TakeSnapshot(
      page, request,
      base::BindOnce(&OnLocated, std::move(reply), std::move(fail)));
}

// `element.files`: gives |files| to the file dialog the page has open or opens
// within `wait_ms`, `choosing_ms` after it opened; `answered` says whether
// there was one.
void GiveFiles(content::WebContents* page,
               const base::DictValue& params,
               RpcReplyCallback reply,
               RpcErrorCallback fail) {
  std::vector<base::FilePath> files;
  if (const base::ListValue* names = params.FindList("files")) {
    for (const base::Value& name : *names) {
      if (name.is_string()) {
        files.push_back(base::FilePath::FromUTF8Unsafe(name.GetString()));
      }
    }
  }
  if (files.empty()) {
    std::move(fail).Run("invalid_params", "no files");
    return;
  }
  FileChooser::Of(*page).Give(
      std::move(files),
      base::Milliseconds(params.FindInt("wait_ms").value_or(0)),
      base::Milliseconds(params.FindInt("choosing_ms").value_or(0)),
      base::BindOnce(
          [](RpcReplyCallback reply, bool answered) {
            std::move(reply).Run(base::DictValue().Set("answered", answered));
          },
          std::move(reply)));
}

}  // namespace

bool IsElementMethod(std::string_view method) {
  return method == "element.locate" || method == "element.files";
}

void DispatchElementMethod(ContextRegistry& registry,
                           std::string_view method,
                           const base::DictValue& params,
                           RpcReplyCallback reply,
                           RpcErrorCallback fail) {
  const std::string* profile_id = params.FindString("profile");
  OpenContext* ctx = profile_id ? registry.Find(*profile_id) : nullptr;
  content::WebContents* page =
      ctx ? ResolvePage(*ctx, params.FindString("page")) : nullptr;
  if (!page) {
    std::move(fail).Run("not_found", ctx ? "no such page" : "unknown context");
    return;
  }
  if (method == "element.locate") {
    Locate(page, params, std::move(reply), std::move(fail));
  } else {
    GiveFiles(page, params, std::move(reply), std::move(fail));
  }
}

}  // namespace luzarix::control
