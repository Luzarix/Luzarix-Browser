// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/control/result_delivery.h"

#include <utility>

#include "base/base64.h"
#include "base/files/file_util.h"

namespace luzarix::control {

namespace {

// A message of lbc/1 is at most 4 MiB; the rest of the answer needs little.
constexpr size_t kMaxInline = 4 * 1024 * 1024 - 4096;

}  // namespace

base::FilePath DeliveryFile(const base::DictValue& params) {
  const base::DictValue* to = params.FindDict("to");
  const std::string* file = to ? to->FindString("file") : nullptr;
  return file ? base::FilePath::FromUTF8Unsafe(*file) : base::FilePath();
}

Delivered Deliver(const base::FilePath& file,
                  const std::vector<uint8_t>& bytes) {
  Delivered out;
  if (!file.empty()) {
    if (base::WriteFile(file, bytes)) {
      out.fields.Set("path", file.AsUTF8Unsafe());
    } else {
      out.problem = "the file could not be written";
    }
    return out;
  }
  std::string text = base::Base64Encode(bytes);
  if (text.size() > kMaxInline) {
    out.problem = "the result is above the message limit: deliver it to a file";
    return out;
  }
  out.fields.Set("data", std::move(text));
  return out;
}

}  // namespace luzarix::control
