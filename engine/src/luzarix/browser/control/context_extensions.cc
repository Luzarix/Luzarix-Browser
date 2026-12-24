// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include <memory>
#include <string>
#include <utility>
#include <vector>

#include "base/functional/bind.h"
#include "chrome/browser/profiles/profile.h"
#include "luzarix/browser/control/context_registry.h"
#include "luzarix/browser/profile_extensions/extension_changes.h"
#include "luzarix/browser/profile_extensions/extension_watcher.h"

namespace luzarix::control {

void ContextRegistry::PrepareContext(OpenContext& ctx,
                                     OpenRequest request,
                                     RpcReplyCallback reply,
                                     RpcErrorCallback fail) {
  std::vector<std::string> enabled = request.extensions.enabled;
  profile_extensions::PrepareExtensions(
      *ctx.profile, std::move(request.extensions),
      base::BindOnce(&ContextRegistry::OnExtensionsPrepared,
                     weak_factory_.GetWeakPtr(), ctx.profile_id,
                     std::move(enabled), std::move(request.start_urls),
                     std::move(reply), std::move(fail)));
}

void ContextRegistry::OnExtensionsPrepared(
    const std::string& profile_id,
    std::vector<std::string> enabled,
    const std::vector<std::string>& start_urls,
    RpcReplyCallback reply,
    RpcErrorCallback fail,
    std::vector<std::string> problems) {
  OpenContext* ctx = Find(profile_id);
  if (!ctx) {
    std::move(fail).Run("invalid_state", "the context was closed");
    return;
  }
  for (std::string& problem : problems) {
    emit_event_.Run("host.warning", base::DictValue()
                                        .Set("category", "extensions")
                                        .Set("message", std::move(problem))
                                        .Set("profile", profile_id));
  }
  ctx->extension_watcher =
      std::make_unique<profile_extensions::ExtensionWatcher>(
          *ctx->profile, std::move(enabled),
          base::BindRepeating(&ContextRegistry::EmitExtensions,
                              base::Unretained(this), profile_id));
  LaunchContextTabs(*ctx, start_urls);
  std::move(reply).Run(base::DictValue());
}

void ContextRegistry::EmitExtensions(const std::string& profile_id,
                                     std::vector<std::string> enabled) {
  base::ListValue ids;
  for (std::string& id : enabled) {
    ids.Append(std::move(id));
  }
  emit_event_.Run("extensions.changed", base::DictValue()
                                            .Set("profile", profile_id)
                                            .Set("enabled", std::move(ids)));
}

}  // namespace luzarix::control
