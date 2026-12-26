// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/protected_video/stand_in_keys.h"

#include <utility>

#include "base/functional/bind.h"
#include "base/location.h"
#include "base/task/sequenced_task_runner.h"
#include "base/time/time.h"
#include "media/base/cdm_promise.h"

namespace luzarix::protected_video {

namespace {

using Exception = media::CdmPromise::Exception;
using media::mojom::CdmPromiseResult;
using media::mojom::CdmPromiseResultPtr;

// The time Windows takes to say no to a session.
constexpr base::TimeDelta kSessionDelay = base::Milliseconds(90);

CdmPromiseResultPtr Done() {
  auto result = CdmPromiseResult::New();
  result->success = true;
  return result;
}

CdmPromiseResultPtr Rejected(Exception exception, const std::string& message) {
  auto result = CdmPromiseResult::New();
  result->success = false;
  result->exception = exception;
  result->system_code = 0;
  result->error_message = message;
  return result;
}

CdmPromiseResultPtr NoSession() {
  return Rejected(Exception::INVALID_STATE_ERROR, "Session not found");
}

}  // namespace

StandInKeys::StandInKeys(base::OnceClosure refused)
    : refused_(std::move(refused)) {}

StandInKeys::~StandInKeys() = default;

void StandInKeys::SetClient(
    mojo::PendingAssociatedRemote<media::mojom::ContentDecryptionModuleClient>
        client) {
  client_.reset();
  client_.Bind(std::move(client));
}

void StandInKeys::SetServerCertificate(
    const std::vector<uint8_t>& certificate_data,
    SetServerCertificateCallback callback) {
  std::move(callback).Run(Done());
}

void StandInKeys::GetStatusForPolicy(media::HdcpVersion min_hdcp_version,
                                     GetStatusForPolicyCallback callback) {
  std::move(callback).Run(Done(), media::CdmKeyInformation::USABLE);
}

void StandInKeys::CreateSessionAndGenerateRequest(
    media::CdmSessionType session_type,
    media::EmeInitDataType init_data_type,
    const std::vector<uint8_t>& init_data,
    CreateSessionAndGenerateRequestCallback callback) {
  if (refused_) {
    std::move(refused_).Run();
  }
  base::SequencedTaskRunner::GetCurrentDefault()->PostDelayedTask(
      FROM_HERE,
      base::BindOnce(std::move(callback),
                     Rejected(Exception::INVALID_STATE_ERROR,
                              "Failed to create session"),
                     std::string()),
      kSessionDelay);
}

void StandInKeys::LoadSession(media::CdmSessionType session_type,
                              const std::string& session_id,
                              LoadSessionCallback callback) {
  std::move(callback).Run(
      Rejected(Exception::NOT_SUPPORTED_ERROR, "Load not supported"),
      std::string());
}

void StandInKeys::UpdateSession(const std::string& session_id,
                                const std::vector<uint8_t>& response,
                                UpdateSessionCallback callback) {
  std::move(callback).Run(NoSession());
}

void StandInKeys::CloseSession(const std::string& session_id,
                               CloseSessionCallback callback) {
  std::move(callback).Run(NoSession());
}

void StandInKeys::RemoveSession(const std::string& session_id,
                                RemoveSessionCallback callback) {
  std::move(callback).Run(NoSession());
}

}  // namespace luzarix::protected_video
