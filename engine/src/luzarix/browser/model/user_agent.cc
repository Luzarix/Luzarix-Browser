// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/model/user_agent.h"

#include <vector>

#include "luzarix/browser/model/context_models.h"
#include "luzarix/core/strings/client_hints.h"
#include "luzarix/core/strings/user_agent.h"

namespace luzarix::model {

namespace {

blink::UserAgentBrandList Brands(const core::DeviceModel& model,
                                 bool full_versions) {
  blink::UserAgentBrandList brands;
  for (const core::BrandVersion& entry :
       core::BrandList(model, full_versions)) {
    brands.emplace_back(entry.brand, entry.version);
  }
  return brands;
}

}  // namespace

blink::UserAgentMetadata UserAgentMetadataOf(const core::DeviceModel& model) {
  blink::UserAgentMetadata metadata;
  metadata.brand_version_list = Brands(model, /*full_versions=*/false);
  metadata.brand_full_version_list = Brands(model, /*full_versions=*/true);
  metadata.full_version = model.engine_version;
  metadata.platform = core::ChPlatform(model);
  metadata.platform_version = core::ChPlatformVersion(model);
  metadata.architecture = core::ChArch(model);
  metadata.model = "";
  metadata.mobile = false;
  metadata.bitness = core::ChBitness(model);
  metadata.wow64 = false;
  metadata.form_factors = {"Desktop"};
  return metadata;
}

hooks::ModelUserAgent UserAgentOfContext(content::BrowserContext* context) {
  hooks::ModelUserAgent result;
  const core::DeviceModel* model = ModelFor(context);
  if (!model) {
    return result;
  }
  if (core::SurfaceOn(*model, "user_agent")) {
    result.user_agent = core::UserAgent(*model);
  }
  if (core::SurfaceOn(*model, "client_hints")) {
    result.metadata = UserAgentMetadataOf(*model);
  }
  return result;
}

}  // namespace luzarix::model
