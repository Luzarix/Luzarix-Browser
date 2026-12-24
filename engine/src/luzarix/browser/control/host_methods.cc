// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/control/host_methods.h"

#include <string>

#include "base/logging.h"

namespace luzarix::control {

base::ListValue AdvertisedCapabilities() {
  base::ListValue list;
  for (const char* cap :
       {"offscreen_window", "input_schedule", "profile_data_key",
        "software_session_keys", "portable_preferences", "cdp", "extensions"}) {
    list.Append(cap);
  }
  return list;
}

void ApplyLogLevel(const base::DictValue& params) {
  const std::string* category = params.FindString("category");
  const std::string* level_name = params.FindString("level");
  if (!category || !level_name || *category != "*") {
    return;
  }
  const std::string& level = *level_name;
  if (level == "off") {
    logging::SetMinLogLevel(logging::LOGGING_FATAL);
  } else if (level == "error") {
    logging::SetMinLogLevel(logging::LOGGING_ERROR);
  } else if (level == "warning") {
    logging::SetMinLogLevel(logging::LOGGING_WARNING);
  } else {
    logging::SetMinLogLevel(logging::LOGGING_INFO);
  }
}

}  // namespace luzarix::control
