// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_HOOKS_FONTS_FONT_FILTER_H_
#define LUZARIX_BROWSER_HOOKS_FONTS_FONT_FILTER_H_

#include <optional>
#include <set>
#include <string>
#include <vector>

#include "base/synchronization/lock.h"
#include "base/thread_annotations.h"
#include "luzarix/core/fonts/font_names.h"

class SkTypeface;

namespace luzarix::hooks {

// Which of the host's fonts a device model's device has (row 12): a font
// file is installed there when one of its faces' names is in the model's
// list (core::FontNameSet). Every way a page finds a font asks here — a
// family by name, the font for a character, local(), queryLocalFonts() — so
// a font is either everywhere or nowhere. Text still renders: the fallback
// for a character only ever picks an installed font, and Blink's last-resort
// families are never hidden.
//
// Thread-safe; the first question builds the host's font index (blocking).
class FontFilter {
 public:
  explicit FontFilter(const std::vector<std::string>& families);
  FontFilter(const FontFilter&) = delete;
  FontFilter& operator=(const FontFilter&) = delete;
  ~FontFilter();

  // |typeface| of the host font manager (a family match or a fallback).
  bool AllowsTypeface(const SkTypeface& typeface) const;

  // A family as a page names it: resolved as the host font manager does. A
  // family the host does not have passes (the host answers "none" anyway).
  bool AllowsFamily(const std::string& family) const;

  // A face by its PostScript or full name (local(), queryLocalFonts()).
  bool AllowsUniqueFont(const std::string& unique_name) const;

 private:
  // Folded paths of the host's font files the model's device has; nullopt
  // when the host has no font index (the filter then passes everything).
  const std::set<std::string>* AllowedFiles() const;

  const core::FontNameSet names_;
  mutable base::Lock lock_;
  mutable std::optional<std::set<std::string>> allowed_files_
      GUARDED_BY(lock_);
  mutable bool index_empty_ GUARDED_BY(lock_) = false;
};

}  // namespace luzarix::hooks

#endif  // LUZARIX_BROWSER_HOOKS_FONTS_FONT_FILTER_H_
