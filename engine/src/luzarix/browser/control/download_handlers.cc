// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/control/download_handlers.h"

#include <string>
#include <utility>

#include "base/files/file_path.h"
#include "luzarix/browser/control/context_downloads.h"

namespace luzarix::control {

namespace {

constexpr std::string_view kList = "downloads.list";
constexpr std::string_view kSetDir = "downloads.set_dir";
constexpr std::string_view kCancel = "downloads.cancel";

}  // namespace

bool IsDownloadMethod(std::string_view method) {
  return method == kList || method == kSetDir || method == kCancel;
}

void DispatchDownloadMethod(ContextRegistry& registry,
                            std::string_view method,
                            const base::DictValue& params,
                            RpcReplyCallback reply,
                            RpcErrorCallback fail) {
  const std::string* profile = params.FindString("profile");
  OpenContext* ctx = profile ? registry.Find(*profile) : nullptr;
  if (!ctx) {
    std::move(fail).Run("not_found", "unknown context");
    return;
  }
  if (method == kList) {
    std::move(reply).Run(
        base::DictValue().Set("downloads", ctx->downloads->List()));
    return;
  }
  if (method == kSetDir) {
    const std::string* path = params.FindString("path");
    const base::FilePath folder =
        path ? base::FilePath::FromUTF8Unsafe(*path) : base::FilePath();
    if (!folder.IsAbsolute() || folder.ReferencesParent()) {
      std::move(fail).Run("invalid_params", "path must be an absolute folder");
      return;
    }
    ctx->downloads->SetFolder(folder);
    std::move(reply).Run(base::DictValue());
    return;
  }
  const std::string* id = params.FindString("download");
  if (!id || !ctx->downloads->Cancel(*id)) {
    std::move(fail).Run("not_found", "no such download in progress");
    return;
  }
  std::move(reply).Run(base::DictValue());
}

}  // namespace luzarix::control
