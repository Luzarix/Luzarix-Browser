// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/control/extension_handlers.h"

#include <optional>
#include <string>
#include <utility>

#include "base/functional/bind.h"
#include "base/memory/weak_ptr.h"
#include "chrome/browser/profiles/profile.h"
#include "luzarix/browser/profile_extensions/installed_extensions.h"
#include "luzarix/browser/profile_extensions/package_install.h"

namespace luzarix::control {

namespace {

using profile_extensions::Package;

void ReplyExtension(Profile& profile,
                    const std::string& id,
                    RpcReplyCallback reply,
                    RpcErrorCallback fail) {
  std::optional<base::DictValue> extension =
      profile_extensions::DescribeExtension(profile, id);
  if (!extension) {
    std::move(fail).Run("not_found", "no such extension");
    return;
  }
  std::move(reply).Run(std::move(*extension));
}

void OnPackageInstalled(base::WeakPtr<Profile> profile,
                        std::string id,
                        std::optional<bool> pin,
                        RpcReplyCallback reply,
                        RpcErrorCallback fail,
                        std::optional<std::string> problem) {
  if (!profile) {
    std::move(fail).Run("invalid_state", "the profile was closed");
    return;
  }
  if (problem) {
    std::move(fail).Run("invalid_params", std::move(*problem));
    return;
  }
  if (pin) {
    profile_extensions::PinExtension(*profile, id, *pin);
  }
  ReplyExtension(*profile, id, std::move(reply), std::move(fail));
}

void Install(Profile& profile,
             const base::DictValue& params,
             RpcReplyCallback reply,
             RpcErrorCallback fail) {
  const std::optional<Package> package =
      profile_extensions::ParsePackage(params.FindDict("package"));
  if (!package) {
    std::move(fail).Run("invalid_params", "package needs id, key and folder");
    return;
  }
  profile_extensions::InstallPackage(
      profile, *package, params.FindBool("enable").value_or(true),
      base::BindOnce(&OnPackageInstalled, profile.GetWeakPtr(), package->id,
                     params.FindBool("pin"), std::move(reply),
                     std::move(fail)));
}

void Update(Profile& profile,
            const std::string& id,
            const base::DictValue& params,
            RpcReplyCallback reply,
            RpcErrorCallback fail) {
  if (const std::optional<bool> enabled = params.FindBool("enabled")) {
    profile_extensions::SwitchExtension(profile, id, *enabled);
  }
  if (const std::optional<bool> pinned = params.FindBool("pinned")) {
    profile_extensions::PinExtension(profile, id, *pinned);
  }
  ReplyExtension(profile, id, std::move(reply), std::move(fail));
}

}  // namespace

bool IsExtensionMethod(std::string_view method) {
  return method.starts_with("extensions.");
}

void DispatchExtensionMethod(ContextRegistry& registry,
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
  Profile& profile = *ctx->profile;
  if (method == "extensions.list") {
    std::move(reply).Run(base::DictValue().Set(
        "extensions", profile_extensions::ListExtensions(profile)));
    return;
  }
  if (method == "extensions.install") {
    Install(profile, params, std::move(reply), std::move(fail));
    return;
  }
  const std::string* id = params.FindString("extension");
  if (!id) {
    std::move(fail).Run("invalid_params", "extension is missing");
    return;
  }
  if (method == "extensions.update") {
    Update(profile, *id, params, std::move(reply), std::move(fail));
    return;
  }
  if (method != "extensions.remove") {
    std::move(fail).Run("not_supported", "unknown extension method");
    return;
  }
  if (!profile_extensions::RemoveExtension(
          profile, *id, base::BindOnce(std::move(reply), base::DictValue()))) {
    std::move(fail).Run("not_found", "no such extension");
  }
}

}  // namespace luzarix::control
