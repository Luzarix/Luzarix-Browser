// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_CONTROL_OPEN_REQUEST_H_
#define LUZARIX_BROWSER_CONTROL_OPEN_REQUEST_H_

#include <array>
#include <cstdint>
#include <string>
#include <vector>

#include "base/files/file_path.h"
#include "base/types/expected.h"
#include "base/values.h"
#include "luzarix/browser/profile_extensions/extension_changes.h"
#include "luzarix/core/device_model.h"

namespace luzarix::control {

// lbc/1 `contexts.open` params, checked.
struct OpenRequest {
  OpenRequest();
  ~OpenRequest();
  OpenRequest(OpenRequest&&);
  OpenRequest& operator=(OpenRequest&&);

  std::string profile_id;
  core::DeviceModel model;
  std::array<uint8_t, 32> data_key = {};
  // `<paths.user_data>/Default`: the profile folder, outside the host's own
  // user data folder.
  base::FilePath profile_path;
  base::FilePath downloads;
  bool restore_session = true;
  std::vector<std::string> start_urls;
  profile_extensions::ExtensionSettings extensions;
  base::ListValue catalog_refs;
  // Chrome's `webrtc.ip_handling_policy` for the model's WebRTC mode in
  // effect (docs/reference/network.md): `proxy_udp` and `direct` gather like Chrome,
  // `tcp_only` and `disabled` send no UDP of their own.
  std::string webrtc_policy;
  // HTTP/3 in effect: off by the profile's choice, or when its proxy carries
  // no UDP.
  bool quic = true;
  // The model's languages for `intl.accept_languages` ("de-DE,de,en-US,en"):
  // navigator.languages and the Accept-Language header follow it (row 6).
  std::string accept_languages;
  // A development host without a gateway runs the context on the direct
  // network (CheckContextNetwork).
  bool direct_network = false;
};

struct OpenProblem {
  std::string kind;
  std::string message;
};

base::expected<OpenRequest, OpenProblem> ParseOpenRequest(
    const base::DictValue& params);

// An isolated host serves one context (ADR 0004): the first context's model
// screen becomes the host's screen and its position the device's, before any
// window or geolocation request exists.
void ApplyToHost(const OpenRequest& request);

}  // namespace luzarix::control

#endif  // LUZARIX_BROWSER_CONTROL_OPEN_REQUEST_H_
