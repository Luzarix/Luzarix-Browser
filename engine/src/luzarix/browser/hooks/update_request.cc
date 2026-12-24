// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/hooks/update_request.h"

#include <atomic>
#include <optional>
#include <string>
#include <utility>

#include "base/json/json_reader.h"
#include "base/json/json_writer.h"
#include "base/memory/raw_ref.h"
#include "base/values.h"
#include "components/update_client/protocol_definition.h"
#include "components/update_client/protocol_parser.h"
#include "components/update_client/protocol_serializer.h"
#include "luzarix/core/strings/update_system.h"
#include "net/base/url_util.h"
#include "url/gurl.h"

namespace luzarix::hooks {

namespace {

constinit std::atomic<UpdateModelSource> g_source{nullptr};

const core::DeviceModel* ModelOf(content::BrowserContext* context) {
  const UpdateModelSource source = g_source.load(std::memory_order_acquire);
  return source ? source(context) : nullptr;
}

void ApplySystem(const core::DeviceModel& model, base::DictValue& request) {
  base::DictValue* os = request.FindDict("os");
  const std::string* host = os ? os->FindString("version") : nullptr;
  const core::UpdateSystem system =
      core::UpdateSystemOf(model, host ? *host : std::string());
  request.Set("@os", system.os);
  request.Set("arch", system.arch);
  if (os) {
    os->Set("platform", system.platform);
    os->Set("version", system.version);
    os->Set("arch", system.machine);
  }
}

void ApplyHardware(const core::DeviceModel& model, base::DictValue& request) {
  base::DictValue* hardware = request.FindDict("hw");
  if (!hardware) {
    return;
  }
  if (model.memory_gb > 0) {
    hardware->Set("physmemory", model.memory_gb);
  }
  // Chrome for another kind of processor has none of these.
  if (model.os.arch == core::CpuArch::kArm64) {
    for (const char* set :
         {"sse", "sse2", "sse3", "ssse3", "sse41", "sse42", "avx"}) {
      hardware->Set(set, false);
    }
  }
}

// Chrome's request in JSON, written again in the same order: its objects are
// sorted by name.
std::string WithModel(const core::DeviceModel& model, std::string request) {
  std::optional<base::DictValue> root =
      base::JSONReader::ReadDict(request, base::JSON_PARSE_RFC);
  base::DictValue* body = root ? root->FindDict("request") : nullptr;
  if (!body) {
    return request;
  }
  if (core::SurfaceOn(model, "user_agent")) {
    ApplySystem(model, *body);
  }
  if (core::SurfaceOn(model, "hardware")) {
    ApplyHardware(model, *body);
  }
  // Whether a company manages the computer is no part of a model.
  if (body->contains("domainjoined")) {
    body->Set("domainjoined", false);
  }
  return base::WriteJsonWithOptions(
             *root, base::JSONWriter::OPTIONS_OMIT_DOUBLE_TYPE_PRESERVATION)
      .value_or(std::move(request));
}

class ModelSerializer final : public update_client::ProtocolSerializer {
 public:
  ModelSerializer(const core::DeviceModel& model,
                  std::unique_ptr<update_client::ProtocolSerializer> chrome)
      : model_(model), chrome_(std::move(chrome)) {}

  std::string Serialize(
      const update_client::protocol_request::Request& request) const override {
    return WithModel(*model_, chrome_->Serialize(request));
  }

 private:
  // A model stays for as long as the host runs.
  const raw_ref<const core::DeviceModel> model_;
  const std::unique_ptr<update_client::ProtocolSerializer> chrome_;
};

class ModelProtocol final : public update_client::ProtocolHandlerFactory {
 public:
  ModelProtocol(const core::DeviceModel& model,
                std::unique_ptr<update_client::ProtocolHandlerFactory> chrome)
      : model_(model), chrome_(std::move(chrome)) {}

  std::unique_ptr<update_client::ProtocolParser> CreateParser() const override {
    return chrome_->CreateParser();
  }

  std::unique_ptr<update_client::ProtocolSerializer> CreateSerializer()
      const override {
    return std::make_unique<ModelSerializer>(*model_,
                                             chrome_->CreateSerializer());
  }

 private:
  const raw_ref<const core::DeviceModel> model_;
  const std::unique_ptr<update_client::ProtocolHandlerFactory> chrome_;
};

}  // namespace

void SetUpdateModelSource(UpdateModelSource source) {
  g_source.store(source, std::memory_order_release);
}

std::unique_ptr<update_client::ProtocolHandlerFactory> WithModelSystem(
    content::BrowserContext* context,
    std::unique_ptr<update_client::ProtocolHandlerFactory> chrome) {
  const core::DeviceModel* model = ModelOf(context);
  if (!model) {
    return chrome;
  }
  return std::make_unique<ModelProtocol>(*model, std::move(chrome));
}

GURL WithModelSystem(content::BrowserContext* context, const GURL& url) {
  const core::DeviceModel* model = ModelOf(context);
  if (!model || !core::SurfaceOn(*model, "user_agent")) {
    return url;
  }
  const core::UpdateSystem system = core::UpdateSystemOf(*model, {});
  return net::AppendOrReplaceQueryParameter(
      net::AppendOrReplaceQueryParameter(url, "os", system.os), "arch",
      system.arch);
}

}  // namespace luzarix::hooks
