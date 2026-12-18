// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/hooks/fonts/font_file_index.h"

#include <string>

#include "base/strings/string_util.h"

namespace luzarix::hooks {

FontFileIndex::FontFileIndex() = default;
FontFileIndex::FontFileIndex(FontFileIndex&&) = default;
FontFileIndex& FontFileIndex::operator=(FontFileIndex&&) = default;
FontFileIndex::~FontFileIndex() = default;

std::string FoldFontPath(const std::string& utf8_path) {
  return base::ToLowerASCII(utf8_path);
}

}  // namespace luzarix::hooks
