// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/control/network_log.h"

#include <optional>
#include <utility>

#include "base/i18n/time_formatting.h"
#include "base/numerics/safe_conversions.h"
#include "base/time/time.h"
#include "net/base/load_timing_info.h"
#include "net/base/net_errors.h"
#include "services/network/public/mojom/fetch_api.mojom.h"
#include "third_party/blink/public/mojom/loader/resource_load_info.mojom.h"
#include "url/gurl.h"

namespace luzarix::control {

namespace {

// The names browser tools use; a fetch, an XMLHttpRequest and a beacon are
// all `xhr`.
std::string ResourceTypeName(network::mojom::RequestDestination destination) {
  using enum network::mojom::RequestDestination;
  switch (destination) {
    case kDocument:
      return "document";
    case kFrame:
    case kIframe:
    case kFencedframe:
      return "iframe";
    case kScript:
    case kAudioWorklet:
    case kPaintWorklet:
      return "script";
    case kWorker:
    case kSharedWorker:
    case kServiceWorker:
      return "worker";
    case kStyle:
    case kXslt:
      return "stylesheet";
    case kImage:
      return "image";
    case kFont:
      return "font";
    case kAudio:
    case kVideo:
    case kTrack:
      return "media";
    case kManifest:
      return "manifest";
    case kObject:
    case kEmbed:
      return "object";
    case kReport:
      return "report";
    case kEmpty:
      return "xhr";
    default:
      return "other";
  }
}

}  // namespace

bool IsNetworkLogMethod(std::string_view method) {
  return method == "network.log.subscribe";
}

void DispatchNetworkLogMethod(ContextRegistry& registry,
                              std::string_view method,
                              const base::DictValue& params,
                              RpcReplyCallback reply,
                              RpcErrorCallback fail) {
  const std::string* profile = params.FindString("profile");
  OpenContext* ctx = profile ? registry.Find(*profile) : nullptr;
  const std::optional<bool> enabled = params.FindBool("enabled");
  if (!ctx || !enabled) {
    std::move(fail).Run(ctx ? "invalid_params" : "not_found",
                        ctx ? "enabled is required" : "unknown context");
    return;
  }
  const std::string* part = params.FindString("url_contains");
  ctx->network_log =
      *enabled ? std::optional(part ? *part : std::string()) : std::nullopt;
  std::move(reply).Run(base::DictValue());
}

base::DictValue NetworkRequestValue(
    const std::string& profile_id,
    const std::string& page_id,
    const blink::mojom::ResourceLoadInfo& load) {
  const net::LoadTimingInfo& timing = load.load_timing_info;
  const base::TimeDelta took =
      timing.request_start.is_null()
          ? base::TimeDelta()
          : base::TimeTicks::Now() - timing.request_start;
  const base::Time started = timing.request_start_time.is_null()
                                 ? base::Time::Now() - took
                                 : timing.request_start_time;
  base::DictValue request;
  request.Set("profile", profile_id);
  request.Set("page", page_id);
  request.Set("url", load.final_url.spec());
  request.Set("method", load.method);
  request.Set("resource_type", ResourceTypeName(load.request_destination));
  request.Set("started_at", base::TimeFormatAsIso8601(started));
  request.Set("duration_ms",
              base::saturated_cast<int>(took.InMillisecondsRoundedUp()));
  request.Set("from_cache", load.was_cached);
  if (load.net_error != net::OK) {
    request.Set("error", net::ErrorToShortString(load.net_error));
  } else if (load.http_status_code > 0) {
    request.Set("status", load.http_status_code);
  }
  return request;
}

}  // namespace luzarix::control
