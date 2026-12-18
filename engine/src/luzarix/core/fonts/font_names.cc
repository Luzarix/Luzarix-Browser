// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/core/fonts/font_names.h"

#include <algorithm>
#include <array>
#include <string>
#include <string_view>
#include <utility>
#include <vector>

namespace luzarix::core {

namespace {

// Chromium's content/browser/renderer_host/dwrite_font_proxy_impl_win.cc:
// the fonts Blink tries in GetLastResortFallbackFont on Windows.
constexpr std::array<std::string_view, 8> kLastResortFamilies = {
    "sans",       "arial",          "ms ui gothic",    "microsoft sans serif",
    "segoe ui",   "calibri",        "times new roman", "courier new"};

}  // namespace

std::string FoldFontName(std::string_view name) {
  const size_t first = name.find_first_not_of(' ');
  if (first == std::string_view::npos) {
    return std::string();
  }
  const size_t last = name.find_last_not_of(' ');
  std::string folded(name.substr(first, last - first + 1));
  for (char& c : folded) {
    if (c >= 'A' && c <= 'Z') {
      c = static_cast<char>(c - 'A' + 'a');
    }
  }
  return folded;
}

bool IsLastResortFamily(std::string_view name) {
  const std::string folded = FoldFontName(name);
  return std::find(kLastResortFamilies.begin(), kLastResortFamilies.end(),
                   folded) != kLastResortFamilies.end();
}

FontNameSet::FontNameSet(const std::vector<std::string>& families) {
  folded_.reserve(families.size());
  for (const std::string& family : families) {
    std::string folded = FoldFontName(family);
    if (!folded.empty()) {
      folded_.push_back(std::move(folded));
    }
  }
  std::sort(folded_.begin(), folded_.end());
  folded_.erase(std::unique(folded_.begin(), folded_.end()), folded_.end());
}

FontNameSet::FontNameSet(const FontNameSet&) = default;
FontNameSet& FontNameSet::operator=(const FontNameSet&) = default;
FontNameSet::~FontNameSet() = default;

bool FontNameSet::Contains(std::string_view family) const {
  return std::binary_search(folded_.begin(), folded_.end(),
                            FoldFontName(family));
}

bool FontNameSet::AllowsFile(const std::vector<std::string>& names) const {
  for (const std::string& name : names) {
    if (Contains(name) || IsLastResortFamily(name)) {
      return true;
    }
  }
  return false;
}

}  // namespace luzarix::core
