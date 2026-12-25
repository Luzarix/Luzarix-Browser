// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/protected_video/claimed_computer.h"

#include <memory>
#include <utility>

#include "base/functional/bind.h"
#include "base/json/values_util.h"
#include "base/location.h"
#include "base/memory/weak_ptr.h"
#include "base/rand_util.h"
#include "base/task/sequenced_task_runner.h"
#include "base/time/time.h"
#include "base/unguessable_token.h"
#include "base/values.h"
#include "base/version.h"
#include "chrome/browser/profiles/profile.h"
#include "chrome/common/pref_names.h"
#include "components/prefs/pref_service.h"
#include "components/prefs/scoped_user_pref_update.h"
#include "luzarix/browser/model/context_models.h"
#include "luzarix/browser/protected_video/stand_in_keys.h"
#include "luzarix/core/media/protected_video.h"
#include "media/base/cdm_capability.h"
#include "mojo/public/cpp/bindings/pending_remote.h"
#include "mojo/public/cpp/bindings/self_owned_receiver.h"
#include "url/origin.h"

namespace luzarix::protected_video {

namespace {

// What Google Chrome 159.0.8154.113 lists on Windows 11 with a Turing card
// (chrome://media-internals, 2026-12-25).
media::CdmCapability HardwareCapability() {
  return media::CdmCapability(
      {media::AudioCodec::kAAC},
      {{media::VideoCodec::kH264, media::VideoCodecInfo()},
       {media::VideoCodec::kHEVC, media::VideoCodecInfo()}},
      {media::EncryptionScheme::kCenc}, {media::CdmSessionType::kTemporary},
      base::Version());
}

// How long Chrome took on the same computer: about 2.5 s for the first keys
// (its process starts), about 80 ms for the next ones.
base::TimeDelta TimeToMakeKeys() {
  static bool process_runs = false;
  const bool first = !std::exchange(process_runs, true);
  return first ? base::Milliseconds(base::RandIntInclusive(1400, 2600))
               : base::Milliseconds(base::RandIntInclusive(60, 130));
}

// Chrome's memory of a site whose protected video failed (the preference its
// MediaFoundationServiceMonitor keeps): 30 days without hardware protection.
void RememberFailure(base::WeakPtr<content::BrowserContext> context,
                     const url::Origin& origin) {
  if (!context) {
    return;
  }
  PrefService* prefs =
      Profile::FromBrowserContext(context.get())->GetPrefs();
  ScopedDictPrefUpdate update(prefs, prefs::kMediaCdmOriginData);
  base::ListValue* times =
      update->EnsureDict(origin.Serialize())
          ->EnsureList(prefs::kHardwareSecureDecryptionDisabledTimes);
  times->clear();
  times->Append(base::TimeToValue(base::Time::Now()));
}

void AnswerWithStandIn(base::OnceClosure refused,
                       hooks::CreateCdmCallback callback) {
  mojo::PendingRemote<media::mojom::ContentDecryptionModule> keys;
  mojo::MakeSelfOwnedReceiver(
      std::make_unique<StandInKeys>(std::move(refused)),
      keys.InitWithNewPipeAndPassReceiver());
  auto context = media::mojom::CdmContext::New();
  context->cdm_id = base::UnguessableToken::Create();
  std::move(callback).Run(std::move(keys), std::move(context),
                          media::CreateCdmStatus::kSuccess);
}

}  // namespace

void OfferAsClaimedComputer(content::BrowserContext* context,
                            hooks::KeySystemCapabilities& capabilities) {
  const core::DeviceModel* model = model::ModelFor(context);
  if (!model || !core::OffersHardwareProtectedVideo(*model)) {
    return;
  }
  capabilities.insert_or_assign(
      hooks::kHardwareProtectedVideo,
      media::KeySystemCapability(
          base::unexpected(media::CdmCapabilityQueryStatus::kUnknown),
          HardwareCapability()));
}

void MakeStandInKeys(content::BrowserContext* context,
                     const url::Origin& origin,
                     hooks::CreateCdmCallback callback) {
  base::SequencedTaskRunner::GetCurrentDefault()->PostDelayedTask(
      FROM_HERE,
      base::BindOnce(&AnswerWithStandIn,
                     base::BindOnce(&RememberFailure, context->GetWeakPtr(),
                                    origin),
                     std::move(callback)),
      TimeToMakeKeys());
}

}  // namespace luzarix::protected_video
