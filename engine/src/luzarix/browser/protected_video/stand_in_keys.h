// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_PROTECTED_VIDEO_STAND_IN_KEYS_H_
#define LUZARIX_BROWSER_PROTECTED_VIDEO_STAND_IN_KEYS_H_

#include <cstdint>
#include <string>
#include <vector>

#include "base/functional/callback.h"
#include "media/mojo/mojom/content_decryption_module.mojom.h"
#include "mojo/public/cpp/bindings/associated_remote.h"
#include "mojo/public/cpp/bindings/pending_associated_remote.h"

namespace luzarix::protected_video {

// Media keys without Windows' PlayReady behind them. They answer like Chrome's
// MediaFoundationCdm (media/cdm/win/media_foundation_cdm.cc) on a computer
// whose protected decoder fails: made and configured, no session starts.
class StandInKeys : public media::mojom::ContentDecryptionModule {
 public:
  // |refused| runs once, with the first license request.
  explicit StandInKeys(base::OnceClosure refused);
  StandInKeys(const StandInKeys&) = delete;
  StandInKeys& operator=(const StandInKeys&) = delete;
  ~StandInKeys() override;

  // media::mojom::ContentDecryptionModule:
  void SetClient(mojo::PendingAssociatedRemote<
                 media::mojom::ContentDecryptionModuleClient> client) override;
  void SetServerCertificate(const std::vector<uint8_t>& certificate_data,
                            SetServerCertificateCallback callback) override;
  void GetStatusForPolicy(media::HdcpVersion min_hdcp_version,
                          GetStatusForPolicyCallback callback) override;
  void CreateSessionAndGenerateRequest(
      media::CdmSessionType session_type,
      media::EmeInitDataType init_data_type,
      const std::vector<uint8_t>& init_data,
      CreateSessionAndGenerateRequestCallback callback) override;
  void LoadSession(media::CdmSessionType session_type,
                   const std::string& session_id,
                   LoadSessionCallback callback) override;
  void UpdateSession(const std::string& session_id,
                     const std::vector<uint8_t>& response,
                     UpdateSessionCallback callback) override;
  void CloseSession(const std::string& session_id,
                    CloseSessionCallback callback) override;
  void RemoveSession(const std::string& session_id,
                     RemoveSessionCallback callback) override;

 private:
  base::OnceClosure refused_;
  // Kept open: the page's side takes a closed pipe for a crashed process.
  mojo::AssociatedRemote<media::mojom::ContentDecryptionModuleClient> client_;
};

}  // namespace luzarix::protected_video

#endif  // LUZARIX_BROWSER_PROTECTED_VIDEO_STAND_IN_KEYS_H_
