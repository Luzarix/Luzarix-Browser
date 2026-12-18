// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/hooks/fonts/font_filter.h"

#include <string>
#include <utility>
#include <vector>

#include "luzarix/browser/hooks/fonts/font_file_index.h"
#include "skia/ext/font_utils.h"
#include "third_party/skia/include/core/SkFontMgr.h"
#include "third_party/skia/include/core/SkFontStyle.h"
#include "third_party/skia/include/core/SkString.h"
#include "third_party/skia/include/core/SkTypeface.h"

namespace luzarix::hooks {

namespace {

std::string ToStd(const SkString& text) {
  return std::string(text.c_str(), text.size());
}

// Every family name |typeface| answers to, for a font outside the index.
std::vector<std::string> FamilyNames(const SkTypeface& typeface) {
  std::vector<std::string> names;
  SkString name;
  typeface.getFamilyName(&name);
  names.push_back(ToStd(name));
  SkTypeface::LocalizedStrings* localized = typeface.createFamilyNameIterator();
  if (localized) {
    SkTypeface::LocalizedString entry;
    while (localized->next(&entry)) {
      names.push_back(ToStd(entry.fString));
    }
    localized->unref();
  }
  return names;
}

}  // namespace

FontFilter::FontFilter(const std::vector<std::string>& families)
    : names_(families) {}

FontFilter::~FontFilter() = default;

const std::set<std::string>* FontFilter::AllowedFiles() const {
  base::AutoLock guard(lock_);
  if (!allowed_files_ && !index_empty_) {
    const FontFileIndex& index = HostFontFiles();
    if (index.names_by_file.empty()) {
      index_empty_ = true;
    } else {
      std::set<std::string> files;
      for (const auto& [path, names] : index.names_by_file) {
        if (names_.AllowsFile(names)) {
          files.insert(path);
        }
      }
      allowed_files_ = std::move(files);
    }
  }
  return allowed_files_ ? &*allowed_files_ : nullptr;
}

bool FontFilter::AllowsTypeface(const SkTypeface& typeface) const {
  const std::set<std::string>* files = AllowedFiles();
  if (!files) {
    return true;
  }
  SkString resource;
  typeface.getResourceName(&resource);
  if (!resource.isEmpty()) {
    const std::string path = FoldFontPath(ToStd(resource));
    if (files->contains(path)) {
      return true;
    }
    if (HostFontFiles().names_by_file.contains(path)) {
      return false;
    }
  }
  // A font the index does not know (installed later, or not from a file).
  return names_.AllowsFile(FamilyNames(typeface));
}

bool FontFilter::AllowsFamily(const std::string& family) const {
  if (family.empty()) {
    return true;
  }
  const sk_sp<SkTypeface> typeface =
      skia::DefaultFontMgr()->matchFamilyStyle(family.c_str(), SkFontStyle());
  return !typeface || AllowsTypeface(*typeface);
}

bool FontFilter::AllowsUniqueFont(const std::string& unique_name) const {
  const std::set<std::string>* files = AllowedFiles();
  if (!files) {
    return true;
  }
  const auto& by_name = HostFontFiles().file_by_unique_name;
  const auto found = by_name.find(core::FoldFontName(unique_name));
  return found != by_name.end() && files->contains(found->second);
}

}  // namespace luzarix::hooks
