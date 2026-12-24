// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_CORE_STRINGS_UPDATE_SYSTEM_H_
#define LUZARIX_CORE_STRINGS_UPDATE_SYSTEM_H_

#include <string>
#include <string_view>

#include "luzarix/core/device_model.h"

namespace luzarix::core {

// The system Chrome names when it asks Google for a package of an extension or
// for a newer one (components/update_client, UpdateQueryParams and
// MakeProtocolRequest()).
struct UpdateSystem {
  // "win", "mac"; "x64", "arm64", "x86".
  std::string os;
  std::string arch;
  // "Windows", "Mac OS X".
  std::string platform;
  // "10.0.26100.4652", "15.5.0".
  std::string version;
  // The processor, whatever Chrome itself was built for: "x86_64", "arm64".
  std::string machine;
};

// The system of |model|. A model names no monthly update of Windows: it is the
// one of |host_version|, the computer's own "10.0.<build>.<update>", and the
// first of the build on a computer without one.
UpdateSystem UpdateSystemOf(const DeviceModel& model,
                            std::string_view host_version);

}  // namespace luzarix::core

#endif  // LUZARIX_CORE_STRINGS_UPDATE_SYSTEM_H_
