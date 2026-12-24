// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_CONTROL_RESULT_DELIVERY_H_
#define LUZARIX_BROWSER_CONTROL_RESULT_DELIVERY_H_

#include <cstdint>
#include <optional>
#include <string>
#include <vector>

#include "base/files/file_path.h"
#include "base/functional/callback.h"
#include "base/values.h"

// Binary results of lba/1 (`Delivery`): inside the answer as base64, or in a
// file whose path the answer names.
namespace luzarix::control {

// The file `to` names; empty for an inline result.
base::FilePath DeliveryFile(const base::DictValue& params);

struct Delivered {
  // `path` or `data` of the result.
  base::DictValue fields;
  // Why it could not be delivered (error kind `resource`).
  std::optional<std::string> problem;
};

// Writes |bytes| to |file|, or encodes them when it is empty. Blocks: for a
// thread pool task.
Delivered Deliver(const base::FilePath& file,
                  const std::vector<uint8_t>& bytes);

}  // namespace luzarix::control

#endif  // LUZARIX_BROWSER_CONTROL_RESULT_DELIVERY_H_
