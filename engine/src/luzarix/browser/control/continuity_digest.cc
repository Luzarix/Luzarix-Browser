// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/control/continuity_digest.h"

#include <map>
#include <memory>
#include <set>
#include <string>
#include <utility>
#include <vector>

#include "base/barrier_closure.h"
#include "base/json/json_writer.h"
#include "base/memory/weak_ptr.h"
#include "base/strings/string_number_conversions.h"
#include "base/strings/utf_string_conversions.h"
#include "base/time/time.h"
#include "base/timer/timer.h"
#include "base/version_info/version_info.h"
#include "chrome/browser/profiles/profile.h"
#include "components/prefs/pref_service.h"
#include "components/services/storage/privileged/mojom/indexed_db_control.mojom.h"
#include "components/services/storage/privileged/mojom/indexed_db_internals_types.mojom.h"
#include "content/public/browser/dom_storage_context.h"
#include "content/public/browser/navigation_controller.h"
#include "content/public/browser/storage_partition.h"
#include "content/public/browser/storage_usage_info.h"
#include "content/public/browser/web_contents.h"
#include "content/public/browser/web_contents_observer.h"
#include "crypto/hash.h"
#include "luzarix/browser/control/cookie_shapes.h"
#include "luzarix/browser/control/isolated_eval.h"
#include "luzarix/browser/control/site_settings_shape.h"
#include "net/cookies/canonical_cookie.h"
#include "services/network/public/mojom/cookie_manager.mojom.h"
#include "url/gurl.h"

namespace luzarix::control {

namespace {

constexpr char kSurfaceDigestScript[] = R"JS((async () => {
  const nav = navigator;
  const ch = nav.userAgentData ? await nav.userAgentData.getHighEntropyValues(
    ["architecture", "bitness", "model", "platformVersion", "fullVersionList",
     "wow64", "formFactors"]) : null;
  const gl = document.createElement("canvas").getContext("webgl2") ||
             document.createElement("canvas").getContext("webgl");
  const dbg = gl && gl.getExtension("WEBGL_debug_renderer_info");
  const cv = document.createElement("canvas");
  cv.width = 160; cv.height = 40;
  const c2 = cv.getContext("2d");
  c2.font = "14px Arial"; c2.fillStyle = "#c50"; c2.fillRect(10, 4, 50, 18);
  c2.fillStyle = "#058"; c2.fillText("Luzarix continuity", 4, 24);
  return {
    navigator: { ua: nav.userAgent, platform: nav.platform,
      cores: nav.hardwareConcurrency, mem: nav.deviceMemory, ch },
    locale: { lang: nav.language, langs: [...nav.languages],
      tz: Intl.DateTimeFormat().resolvedOptions().timeZone },
    screen: { w: screen.width, h: screen.height, aw: screen.availWidth,
      ah: screen.availHeight, depth: screen.colorDepth, dpr: devicePixelRatio },
    webgl: gl ? {
      vendor: gl.getParameter(dbg ? dbg.UNMASKED_VENDOR_WEBGL : gl.VENDOR),
      renderer: gl.getParameter(dbg ? dbg.UNMASKED_RENDERER_WEBGL : gl.RENDERER)
    } : null,
    canvas: cv.toDataURL()
  };
})())JS";

std::string Sha256OfString(std::string_view text) {
  return base::HexEncodeLower(crypto::hash::Sha256(base::as_byte_span(text)));
}

std::string Sha256OfValue(const base::ValueView& value) {
  return Sha256OfString(base::WriteJson(value).value_or("null"));
}

class DigestCollector : public content::WebContentsObserver {
 public:
  DigestCollector(Profile* profile,
                  base::ListValue catalog,
                  RpcReplyCallback reply)
      : profile_(profile),
        catalog_(std::move(catalog)),
        reply_(std::move(reply)) {}

  void Start() {
    barrier_ = base::BarrierClosure(
        3, base::BindOnce(&DigestCollector::Finish, base::Unretained(this)));
    content::StoragePartition* part = profile_->GetDefaultStoragePartition();
    part->Flush();
    part->GetCookieManagerForBrowserProcess()->GetAllCookies(
        base::BindOnce(&DigestCollector::OnCookies, base::Unretained(this)));
    part->GetDOMStorageContext()->GetLocalStorageUsage(base::BindOnce(
        &DigestCollector::OnLocalStorage, base::Unretained(this), part));
    // The page probe answers within the evaluation's deadline; this is the
    // last guard against a probe page that never loads.
    probe_timeout_.Start(FROM_HERE, base::Seconds(20),
                         base::BindOnce(&DigestCollector::OnSurfaces,
                                        weak_factory_.GetWeakPtr(),
                                        base::DictValue()));
    probe_contents_ = content::WebContents::Create(
        content::WebContents::CreateParams(profile_));
    Observe(probe_contents_.get());
    // A real document (not the initial about:blank, which may have no
    // renderer yet) whose load completes in the renderer.
    probe_contents_->GetController().LoadURL(
        GURL("data:text/html,<!doctype html><title>probe</title>"),
        content::Referrer(), ui::PAGE_TRANSITION_TYPED, std::string());
  }

 private:
  void DocumentOnLoadCompletedInPrimaryMainFrame() override {
    if (probed_) {
      return;
    }
    probed_ = true;
    EvaluateInPage(
        probe_contents_.get(), kSurfaceDigestScript,
        /*isolated_world=*/true, /*await_promise=*/true, base::Seconds(10),
        base::BindOnce(&DigestCollector::OnSurfaces,
                       weak_factory_.GetWeakPtr()));
  }

  void OnSurfaces(base::DictValue eval) {
    if (surfaces_done_) {
      return;
    }
    surfaces_done_ = true;
    probe_timeout_.Stop();
    if (const base::DictValue* groups = eval.FindDict("value")) {
      for (const auto [name, val] : *groups) {
        surfaces_.Set(name, Sha256OfValue(val));
      }
    }
    Observe(nullptr);
    probe_contents_.reset();
    barrier_.Run();
  }

  void OnCookies(const net::CookieList& list) {
    cookies_ = FormatCookieShapes(list);
    barrier_.Run();
  }

  void OnLocalStorage(content::StoragePartition* part,
                      const std::vector<content::StorageUsageInfo>& infos) {
    for (const content::StorageUsageInfo& info : infos) {
      const std::string origin = info.storage_key.origin().Serialize();
      origins_[origin].kinds.insert("local_storage");
      origins_[origin].tokens.insert("ls:" + origin);
    }
    part->GetIndexedDBControl().GetAllBucketsDetails(
        base::BindOnce(&DigestCollector::OnIndexedDb, base::Unretained(this)));
  }

  void OnIndexedDb(bool /*incognito*/,
                   std::vector<storage::mojom::IdbOriginMetadataPtr> details) {
    for (const auto& origin_meta : details) {
      const std::string origin = origin_meta->origin.Serialize();
      for (const auto& sk : origin_meta->storage_keys) {
        for (const auto& bucket : sk->buckets) {
          if (bucket->databases.empty()) {
            continue;
          }
          origins_[origin].kinds.insert("indexed_db");
          for (const auto& db : bucket->databases) {
            origins_[origin].tokens.insert("idb:" +
                                           base::UTF16ToUTF8(db->name));
          }
        }
      }
    }
    barrier_.Run();
  }

  void Finish() {
    base::DictValue storage;
    for (const auto& [origin, entry] : origins_) {
      base::ListValue kinds;
      for (const std::string& kind : entry.kinds) {
        kinds.Append(kind);
      }
      std::string joined;
      for (const std::string& token : entry.tokens) {
        joined.append(token).push_back('\n');
      }
      storage.Set(origin, base::DictValue()
                              .Set("kinds", std::move(kinds))
                              .Set("keys", Sha256OfString(joined)));
    }
    const base::DictValue& exceptions =
        profile_->GetPrefs()->GetDict("profile.content_settings.exceptions");
    base::DictValue digest;
    digest.Set("engine", version_info::GetVersionNumber());
    digest.Set("surfaces", std::move(surfaces_));
    digest.Set("cookies", std::move(cookies_));
    digest.Set("storage", std::move(storage));
    digest.Set("site_settings", Sha256OfValue(SiteSettingsShape(exceptions)));
    digest.Set("catalog", std::move(catalog_));
    auto cb = std::move(reply_);
    delete this;
    std::move(cb).Run(std::move(digest));
  }

  struct OriginRecord {
    std::set<std::string> kinds;
    std::set<std::string> tokens;
  };

  raw_ptr<Profile> profile_;
  base::ListValue catalog_;
  RpcReplyCallback reply_;
  base::RepeatingClosure barrier_;
  std::unique_ptr<content::WebContents> probe_contents_;
  bool probed_ = false;
  bool surfaces_done_ = false;
  base::OneShotTimer probe_timeout_;
  base::DictValue surfaces_;
  base::ListValue cookies_;
  std::map<std::string, OriginRecord> origins_;
  base::WeakPtrFactory<DigestCollector> weak_factory_{this};
};

}  // namespace

void ComputeContinuityDigest(OpenContext& context,
                             RpcReplyCallback reply,
                             RpcErrorCallback fail) {
  if (!context.profile) {
    std::move(fail).Run("invalid_state", "profile not loaded");
    return;
  }
  (new DigestCollector(context.profile, context.catalog_refs.Clone(),
                       std::move(reply)))
      ->Start();
}

}  // namespace luzarix::control
